use std::time::Duration;

use stenograf_lib::core::export;
use stenograf_lib::core::i18n::CliUnits;

pub fn format_bytes(bytes: u64, units: &CliUnits) -> String {
    let mb = bytes as f64 / 1_048_576.0;
    if mb >= 1024.0 {
        format!("{:.2} {}", mb / 1024.0, units.gigabytes)
    } else {
        format!("{mb:.1} {}", units.megabytes)
    }
}

pub fn format_duration(d: Duration, units: &CliUnits) -> String {
    let ms = d.as_millis() as u64;
    if ms < 60_000 {
        format!("{:.1} {}", d.as_secs_f64(), units.seconds)
    } else {
        export::format_clock(ms)
    }
}

/// "×42.5" = seconds of audio per second of recognition.
pub fn speed_factor(audio_ms: u64, seconds: f64) -> String {
    if seconds <= 0.0 {
        return "×—".into();
    }
    format!("×{:.1}", audio_ms as f64 / 1000.0 / seconds)
}
