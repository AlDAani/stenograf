use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum OutputMode {
    NextToSource,
    Folder,
    LibraryOnly,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ExportFormat {
    Txt,
    Md,
    Srt,
    Vtt,
    Docx,
    Json,
}

impl ExportFormat {
    pub fn extension(self) -> &'static str {
        match self {
            ExportFormat::Txt => "txt",
            ExportFormat::Md => "md",
            ExportFormat::Srt => "srt",
            ExportFormat::Vtt => "vtt",
            ExportFormat::Docx => "docx",
            ExportFormat::Json => "json",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub enum UiLanguage {
    #[default]
    System,
    Ru,
    En,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Replacement {
    pub from: String,
    pub to: String,
    pub whole_word: bool,
    pub case_sensitive: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    pub model_id: String,
    /// Recognition language: "auto" or an ISO code.
    pub language: String,
    pub ui_language: UiLanguage,
    pub output_mode: OutputMode,
    pub output_dir: Option<String>,
    pub auto_export: Vec<ExportFormat>,
    pub timestamps_in_text: bool,
    pub remove_fillers: bool,
    pub replacements: Vec<Replacement>,
    pub skip_unchanged: bool,
    pub auto_start: bool,
    pub auto_update: bool,
    /// "system" | "light" | "dark"
    pub theme: String,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            model_id: "gigaam-v4".into(),
            language: "auto".into(),
            ui_language: UiLanguage::System,
            output_mode: OutputMode::LibraryOnly,
            output_dir: None,
            auto_export: vec![ExportFormat::Txt],
            timestamps_in_text: true,
            remove_fillers: false,
            replacements: Vec::new(),
            skip_unchanged: true,
            auto_start: true,
            auto_update: true,
            theme: "system".into(),
        }
    }
}
