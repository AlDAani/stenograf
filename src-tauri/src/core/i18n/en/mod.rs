mod cli;

use super::{ErrorMessages, ExportMessages, Messages};

pub static MESSAGES: Messages = Messages {
    export: ExportMessages {
        duration: "Duration",
        model: "Model",
        date: "Date",
        untitled: "Transcript",
        format_date,
        speaker_me: "Me",
        speaker_them: "Other side",
        speaker_n,
    },
    errors: ErrorMessages {
        io: "Cannot read or write the file",
        decode: "Cannot extract the audio",
        unsupported_audio: "This audio format is not supported; install ffmpeg",
        no_audio_track: "The file has no audio track",
        source_missing: "The source file is gone",
        model_missing: "The model is not installed",
        engine: "Speech recognition failed",
        download: "Download failed",
        checksum: "The downloaded model is damaged",
        canceled: "Canceled",
        not_found: "Not found",
        export: "Export failed",
        other: "Something went wrong",
    },
    startup_failed_title: "Stenograf could not start",
    startup_failed_body: "Cannot prepare the data folder.",
    cli: cli::MESSAGES,
};

fn format_date(year: i64, month: u32, day: u32) -> String {
    const MONTHS: [&str; 12] =
        ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
    format!("{day} {} {year}", MONTHS[(month.clamp(1, 12) - 1) as usize])
}

fn speaker_n(n: u32) -> String {
    format!("Speaker {n}")
}
