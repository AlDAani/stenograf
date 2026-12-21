use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{ChildStdout, Command, Stdio};

use serde::Deserialize;

use crate::core::error::{AppError, AppResult};

const ENV_BIN: &str = "STENOGRAF_CAPTURE_BIN";
const BIN_NAME: &str = "stenograf-capture";
const DEV_BIN: &str = "binaries/stenograf-capture-aarch64-apple-darwin";

#[derive(Debug, Deserialize, PartialEq)]
#[serde(tag = "t", rename_all = "camelCase")]
pub enum HelperLine {
    Started,
    Level {
        me: f32,
        them: f32,
    },
    Warning {
        code: String,
        message: String,
    },
    Error {
        code: String,
        message: String,
    },
    #[serde(rename_all = "camelCase")]
    Stopped {
        duration_ms: u64,
    },
}

pub fn resolve_bin() -> AppResult<PathBuf> {
    if let Some(p) = std::env::var_os(ENV_BIN) {
        return Ok(PathBuf::from(p));
    }
    let beside =
        std::env::current_exe().ok().and_then(|exe| exe.parent().map(|d| d.join(BIN_NAME)));
    let dev = Path::new(env!("CARGO_MANIFEST_DIR")).join(DEV_BIN);
    beside
        .into_iter()
        .chain(std::iter::once(dev))
        .find(|p| p.is_file())
        .ok_or_else(|| AppError::Other(format!("capture helper not found ({BIN_NAME})")))
}

pub fn spawn(bin: &Path, dir: &Path) -> AppResult<std::process::Child> {
    Command::new(bin)
        .arg("record")
        .arg("--dir")
        .arg(dir)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::inherit())
        .spawn()
        .map_err(|e| AppError::Other(format!("cannot start capture helper: {e}")))
}

pub fn read_lines(stdout: ChildStdout, mut on_line: impl FnMut(HelperLine)) {
    for line in BufReader::new(stdout).lines() {
        let Ok(line) = line else { break };
        match serde_json::from_str::<HelperLine>(&line) {
            Ok(parsed) => on_line(parsed),
            Err(_) => log::debug!("capture: {line}"),
        }
    }
}
