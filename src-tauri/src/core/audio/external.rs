//! Converts what symphonia cannot read to a temporary 16 kHz mono WAV with
//! ffmpeg, or afconvert on macOS, and reads it back.

use std::io::{BufRead, BufReader, Read};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitStatus, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::thread::JoinHandle;
use std::time::{Duration, SystemTime};

use super::progress::Progress;
use super::wav;
use crate::core::cancel::CancelFlag;
use crate::core::error::{AppError, AppResult};

const TEMP_PREFIX: &str = "stenograf-";
const TEMP_SUFFIX: &str = ".wav";
/// A converter writes its output continuously, so a WAV untouched this long
/// belongs to no live conversion.
const STALE_WAV_AGE: Duration = Duration::from_secs(6 * 60 * 60);

struct TempFile(PathBuf);

impl Drop for TempFile {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

pub(super) enum Tool {
    Ffmpeg(PathBuf),
    #[cfg(target_os = "macos")]
    Afconvert(PathBuf),
}

impl Tool {
    fn name(&self) -> &'static str {
        match self {
            Tool::Ffmpeg(_) => "ffmpeg",
            #[cfg(target_os = "macos")]
            Tool::Afconvert(_) => "afconvert",
        }
    }

    /// ffmpeg reads nearly every codec, so its failure means broken data.
    /// afconvert's failure may be a codec ffmpeg would read.
    fn failure(&self, detail: String) -> AppError {
        match self {
            Tool::Ffmpeg(_) => AppError::Decode(detail),
            #[cfg(target_os = "macos")]
            Tool::Afconvert(_) => AppError::UnsupportedAudio(detail),
        }
    }

    fn command(&self, input: &Path, output: &Path) -> Command {
        match self {
            Tool::Ffmpeg(exe) => {
                let mut c = Command::new(exe);
                c.arg("-nostdin")
                    .args(["-hide_banner", "-loglevel", "error", "-y", "-i"])
                    .arg(input)
                    // The first audio stream, as the symphonia path picks; ffmpeg's
                    // default is the one with most channels. No audio fails with
                    // "matches no streams".
                    .args(["-map", "0:a:0"])
                    .args(["-vn", "-ac", "1", "-ar", "16000", "-c:a", "pcm_s16le", "-f", "wav"])
                    .args(["-progress", "pipe:1", "-nostats"])
                    .arg(output);
                c
            }
            #[cfg(target_os = "macos")]
            Tool::Afconvert(exe) => {
                let mut c = Command::new(exe);
                c.args(["-f", "WAVE", "-d", "LEI16@16000", "-c", "1"]).arg(input).arg(output);
                c
            }
        }
    }
}

/// An app started from Finder gets a minimal PATH, so the usual Homebrew and
/// MacPorts places are searched too.
fn find_ffmpeg() -> Option<PathBuf> {
    let exe = if cfg!(windows) { "ffmpeg.exe" } else { "ffmpeg" };
    let mut dirs: Vec<PathBuf> =
        std::env::var_os("PATH").map(|p| std::env::split_paths(&p).collect()).unwrap_or_default();
    if cfg!(target_os = "macos") {
        for d in ["/opt/homebrew/bin", "/usr/local/bin", "/opt/local/bin"] {
            dirs.push(PathBuf::from(d));
        }
    }
    dirs.into_iter().map(|d| d.join(exe)).find(|p| p.is_file())
}

fn find_tool() -> Option<Tool> {
    if let Some(p) = find_ffmpeg() {
        return Some(Tool::Ffmpeg(p));
    }
    #[cfg(target_os = "macos")]
    {
        let p = PathBuf::from("/usr/bin/afconvert");
        if p.is_file() {
            return Some(Tool::Afconvert(p));
        }
    }
    None
}

#[cfg(test)]
pub(super) fn ffmpeg_available() -> bool {
    find_ffmpeg().is_some()
}

/// `duration_secs` turns ffmpeg's position into progress. `no_known_audio`:
/// symphonia saw no track that even looks like audio, so afconvert's "no
/// audio data" counts as proof. Errors: `Canceled`, `NoAudioTrack` when the
/// tool positively found no audio, `UnsupportedAudio` when no tool can read
/// it, `Decode` when ffmpeg failed.
pub(super) fn convert(
    input: &Path,
    cancel: &CancelFlag,
    progress: &mut Progress,
    duration_secs: Option<f64>,
    no_known_audio: bool,
) -> AppResult<Vec<f32>> {
    let tool = find_tool().ok_or_else(|| AppError::UnsupportedAudio(String::new()))?;
    let temp_dir = std::env::temp_dir();
    remove_stale_wavs(&temp_dir);
    let tmp =
        TempFile(temp_dir.join(format!("{TEMP_PREFIX}{}{TEMP_SUFFIX}", uuid::Uuid::new_v4())));

    let mut cmd = tool.command(input, &tmp.0);
    cmd.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    let mut child =
        cmd.spawn().map_err(|e| tool.failure(format!("cannot start {}: {e}", tool.name())))?;

    // Both pipes are drained on threads so the child never blocks on a full pipe.
    let position_us = Arc::new(AtomicU64::new(0));
    let stdout_thread = child.stdout.take().map(|out| {
        let pos = Arc::clone(&position_us);
        std::thread::spawn(move || {
            for line in BufReader::new(out).lines().map_while(Result::ok) {
                // `out_time_ms=` is in microseconds too.
                let value =
                    line.strip_prefix("out_time_us=").or_else(|| line.strip_prefix("out_time_ms="));
                if let Some(us) = value.and_then(|v| v.trim().parse::<u64>().ok()) {
                    pos.store(us, Ordering::Relaxed);
                }
            }
        })
    });
    let stderr_thread: Option<JoinHandle<String>> = child.stderr.take().map(|mut err| {
        std::thread::spawn(move || {
            let mut buf = Vec::new();
            let _ = err.read_to_end(&mut buf);
            String::from_utf8_lossy(&buf).into_owned()
        })
    });

    let status = wait_cancelable(&mut child, cancel, || {
        if let Some(total) = duration_secs.filter(|d| *d > 0.0) {
            let secs = position_us.load(Ordering::Relaxed) as f64 / 1e6;
            // Leaves room for the WAV read that follows.
            progress.report((0.95 * secs / total) as f32);
        }
    });
    if let Some(t) = stdout_thread {
        let _ = t.join();
    }
    let stderr = stderr_thread.and_then(|t| t.join().ok()).unwrap_or_default();
    let status = status?;

    if !status.success() {
        return Err(failure_error(&tool, status, &stderr, no_known_audio));
    }
    wav::read_16k_mono(&tmp.0, cancel)
}

fn failure_error(tool: &Tool, status: ExitStatus, stderr: &str, no_known_audio: bool) -> AppError {
    let lower = stderr.to_lowercase();
    if lower.contains("does not contain any stream")
        || lower.contains("matches no streams")
        || lower.contains("output file is empty")
    {
        return AppError::NoAudioTrack;
    }
    if no_known_audio && afconvert_found_no_audio(tool, stderr) {
        return AppError::NoAudioTrack;
    }
    let last_line = stderr.lines().rev().find(|l| !l.trim().is_empty()).unwrap_or("").trim();
    let detail = if last_line.is_empty() { status.to_string() } else { last_line.to_string() };
    tool.failure(format!("{}: {detail}", tool.name()))
}

/// Core Audio answers `'dta?'` for a video-only MP4/MOV (no audio data) and
/// `'typ?'` for a container it cannot read at all (MKV), which says nothing
/// about the audio.
#[cfg_attr(not(target_os = "macos"), allow(unused_variables))]
pub(super) fn afconvert_found_no_audio(tool: &Tool, stderr: &str) -> bool {
    match tool {
        Tool::Ffmpeg(_) => false,
        #[cfg(target_os = "macos")]
        Tool::Afconvert(_) => stderr.contains("('dta?')"),
    }
}

fn wait_cancelable(
    child: &mut Child,
    cancel: &CancelFlag,
    mut on_tick: impl FnMut(),
) -> AppResult<ExitStatus> {
    loop {
        if cancel.is_canceled() {
            let _ = child.kill();
            let _ = child.wait();
            return Err(AppError::Canceled);
        }
        match child.try_wait() {
            Ok(Some(status)) => return Ok(status),
            Ok(None) => {
                on_tick();
                std::thread::sleep(Duration::from_millis(50));
            }
            Err(e) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(AppError::Io(e));
            }
        }
    }
}

/// A killed process (Ctrl+C in the CLI, a crash) skips `TempFile`'s drop and
/// can leave gigabytes behind; on Windows the windowless converter may keep
/// writing after the CLI is gone.
fn remove_stale_wavs(dir: &Path) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    let now = SystemTime::now();
    for entry in entries.flatten() {
        let name = entry.file_name();
        let Some(name) = name.to_str() else { continue };
        if !(name.starts_with(TEMP_PREFIX) && name.ends_with(TEMP_SUFFIX)) {
            continue;
        }
        let stale = entry
            .metadata()
            .ok()
            .filter(|m| m.is_file())
            .and_then(|m| m.modified().ok())
            .and_then(|t| now.duration_since(t).ok())
            .is_some_and(|age| age > STALE_WAV_AGE);
        if stale {
            let _ = std::fs::remove_file(entry.path());
        }
    }
}
