pub struct CliMessages {
    pub usage: &'static str,
    pub help_hint: &'static str,
    pub error: fn(&str) -> String,
    pub args: CliArgMessages,
    pub units: CliUnits,
    pub stages: CliStages,
    pub skipped: fn(&str) -> String,
    pub empty_folder: fn(&str) -> String,
    pub file_not_found: fn(&str) -> String,
    pub no_media: &'static str,
    pub models_dir: fn(&str) -> String,
    pub no_app_data_dir: &'static str,
    pub unknown_model: fn(&str) -> String,
    pub installed: &'static str,
    pub not_installed: &'static str,
    pub recommended: &'static str,
    pub available_models: fn(&str) -> String,
    pub already_installed: fn(&str, &str) -> String,
    pub downloading: fn(&str, &str) -> String,
    pub download_detail: fn(&str, &str, &str) -> String,
    pub downloaded: fn(&str, &str) -> String,
    pub download_hint: fn(&str) -> String,
    pub run_header: fn(&str, usize) -> String,
    pub file_report: fn(&FileReport<'_>) -> String,
    pub renamed: &'static str,
    pub summary: fn(&RunSummary<'_>) -> String,
    pub meeting_header: fn(&str, &str) -> String,
    pub meeting_report: fn(&MeetingReport<'_>) -> String,
}

pub struct CliArgMessages {
    pub unknown_command: fn(&str) -> String,
    pub unknown_option: fn(&str) -> String,
    pub missing_value: fn(&str) -> String,
    pub takes_no_value: fn(&str) -> String,
    pub invalid_text: fn(&str) -> String,
    pub extra_argument: fn(&str) -> String,
    pub unknown_format: fn(&str) -> String,
    pub no_formats: &'static str,
    pub unknown_lang: fn(&str) -> String,
    pub missing_model_id: &'static str,
    pub one_model_only: &'static str,
    pub no_inputs: &'static str,
}

pub struct CliUnits {
    pub megabytes: &'static str,
    pub gigabytes: &'static str,
    pub seconds: &'static str,
}

pub struct CliStages {
    pub download: &'static str,
    pub verify: &'static str,
    pub decode: &'static str,
    pub recognize: &'static str,
}

pub struct FileReport<'a> {
    pub audio: &'a str,
    pub recognition: &'a str,
    pub speed: &'a str,
    pub words: usize,
}

pub struct RunSummary<'a> {
    pub done: usize,
    pub failed: usize,
    pub audio: &'a str,
    pub recognition: &'a str,
    pub recognition_speed: &'a str,
    pub total: &'a str,
    pub total_speed: &'a str,
}

pub struct MeetingReport<'a> {
    pub audio: &'a str,
    pub recognition: &'a str,
    pub speed: &'a str,
    pub segments: usize,
    pub speakers_on_call: usize,
    pub echo_dropped: usize,
}
