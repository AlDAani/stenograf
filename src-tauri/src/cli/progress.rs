use std::io::{IsTerminal, Write};
use std::time::{Duration, Instant};

/// One progress line on stderr: redrawn in place on a terminal, otherwise
/// printed at most every 10 % so logs stay short.
///
/// The old line is cleared by padding with spaces rather than the ANSI
/// "erase line" sequence, which the classic Windows console prints literally
/// unless VT processing is on.
pub struct ProgressLine {
    pub(crate) tty: bool,
    active: bool,
    pub(crate) drawn_width: usize,
    last_draw: Option<Instant>,
    last_label: String,
    last_decile: i32,
}

impl ProgressLine {
    pub fn new() -> Self {
        Self {
            tty: std::io::stderr().is_terminal(),
            active: false,
            drawn_width: 0,
            last_draw: None,
            last_label: String::new(),
            last_decile: -1,
        }
    }

    pub fn update(&mut self, label: &str, fraction: f32, detail: &str) {
        let pct = (fraction.clamp(0.0, 1.0) * 100.0).floor() as i32;
        let line = if detail.is_empty() {
            format!("  {label}: {pct}%")
        } else {
            format!("  {label}: {pct}%  {detail}")
        };
        let mut err = std::io::stderr().lock();
        if self.tty {
            let due = self.last_draw.is_none_or(|t| t.elapsed() >= Duration::from_millis(100));
            if due || label != self.last_label || pct >= 100 {
                let width = line.chars().count();
                let pad = self.drawn_width.saturating_sub(width);
                let _ = write!(err, "\r{line}{:pad$}", "");
                let _ = err.flush();
                self.drawn_width = width;
                self.last_draw = Some(Instant::now());
                self.active = true;
            }
        } else {
            let decile = pct / 10;
            if label != self.last_label || decile != self.last_decile {
                let _ = writeln!(err, "{line}");
                self.last_decile = decile;
            }
        }
        if label != self.last_label {
            self.last_label = label.to_string();
        }
    }

    pub fn finish(&mut self) {
        if self.tty && self.active {
            let mut err = std::io::stderr().lock();
            let _ = write!(err, "\r{:width$}\r", "", width = self.drawn_width);
            let _ = err.flush();
        }
        self.active = false;
        self.drawn_width = 0;
        self.last_draw = None;
        self.last_label.clear();
        self.last_decile = -1;
    }
}
