use std::io::Write;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use tauri::{AppHandle, State};

use super::finish;
use super::helper::{self, HelperLine};
use super::status::{RecordingSnapshot, RecordingStatus, Session};
use crate::app::commands::blocking;
use crate::app::state::AppState;
use crate::core::error::{AppError, AppResult};
use crate::core::types::{ErrorCode, ErrorInfo};

const STOP_GRACE: Duration = Duration::from_secs(5);

fn now_ms() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0)
}

#[tauri::command]
pub async fn recording_state(state: State<'_, AppState>) -> AppResult<RecordingSnapshot> {
    Ok(state.recorder.get())
}

#[tauri::command]
pub async fn start_recording(
    app: AppHandle,
    state: State<'_, AppState>,
) -> AppResult<RecordingSnapshot> {
    let state = state.inner().clone();
    blocking(move || start(&app, &state)).await
}

#[tauri::command]
pub async fn stop_recording(
    app: AppHandle,
    state: State<'_, AppState>,
) -> AppResult<RecordingSnapshot> {
    let state = state.inner().clone();
    blocking(move || stop(&app, &state)).await
}

pub fn start(app: &AppHandle, state: &AppState) -> AppResult<RecordingSnapshot> {
    let recorder = &state.recorder;
    let mut session = recorder.session.lock();
    let busy =
        matches!(recorder.get().status, RecordingStatus::Recording | RecordingStatus::Processing);
    if session.is_some() || busy {
        return Err(AppError::Other("a recording is already in progress".into()));
    }
    let bin = helper::resolve_bin()?;
    let dir = state.data_dir.join("recordings").join(uuid::Uuid::new_v4().to_string());
    std::fs::create_dir_all(&dir)?;
    let mut child = helper::spawn(&bin, &dir)?;
    let stdin = child.stdin.take();
    let stdout = child.stdout.take();
    *session = Some(Session { child, stdin, dir });
    drop(session);

    recorder.update(app, |s| {
        *s = RecordingSnapshot {
            status: RecordingStatus::Recording,
            started_at: Some(now_ms()),
            ..Default::default()
        }
    });

    if let Some(stdout) = stdout {
        let app = app.clone();
        let state = state.clone();
        std::thread::spawn(move || watch(&app, &state, stdout));
    }
    Ok(recorder.get())
}

fn watch(app: &AppHandle, state: &AppState, stdout: std::process::ChildStdout) {
    let recorder = &state.recorder;
    helper::read_lines(stdout, |line| match line {
        HelperLine::Level { me, them } => recorder.update_levels(app, me, them),
        HelperLine::Warning { code, message } => log::warn!("capture warning {code}: {message}"),
        HelperLine::Error { code, message } => fail(app, state, format!("{code}: {message}")),
        HelperLine::Started | HelperLine::Stopped { .. } => {}
    });
    if recorder.get().status == RecordingStatus::Recording {
        fail(app, state, "capture helper exited".into());
    }
}

fn fail(app: &AppHandle, state: &AppState, detail: String) {
    log::error!("recording failed: {detail}");
    if let Some(mut s) = state.recorder.session.lock().take() {
        let _ = s.child.kill();
        let _ = s.child.wait();
    }
    state.recorder.update(app, |s| {
        s.status = RecordingStatus::Error;
        s.error = Some(ErrorInfo { code: ErrorCode::Other, detail: Some(detail) });
    });
}

pub fn stop(app: &AppHandle, state: &AppState) -> AppResult<RecordingSnapshot> {
    let recorder = &state.recorder;
    let Some(mut session) = recorder.session.lock().take() else {
        return Err(AppError::Other("no recording in progress".into()));
    };
    recorder.update(app, |s| {
        s.status = RecordingStatus::Processing;
        s.me = 0.0;
        s.them = 0.0;
        s.progress = 0.0;
    });
    if let Some(mut stdin) = session.stdin.take() {
        let _ = stdin.write_all(b"stop\n");
    }
    let deadline = Instant::now() + STOP_GRACE;
    loop {
        match session.child.try_wait() {
            Ok(Some(_)) => break,
            Ok(None) if Instant::now() < deadline => std::thread::sleep(Duration::from_millis(50)),
            _ => {
                let _ = session.child.kill();
                let _ = session.child.wait();
                break;
            }
        }
    }
    let app = app.clone();
    let state = state.clone();
    let dir = session.dir;
    std::thread::spawn(move || finish::run(&app, &state, &dir));
    Ok(recorder.get())
}
