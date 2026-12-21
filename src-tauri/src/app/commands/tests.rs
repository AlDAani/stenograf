use crate::core::i18n::Locale;
use crate::core::types::{OutputMode, Settings};

use super::export::{export_target, ExportOptionsArg, ExportTarget};

fn settings(mode: OutputMode, out: Option<&str>) -> Settings {
    Settings { output_mode: mode, output_dir: out.map(Into::into), ..Settings::default() }
}

#[test]
fn explicit_dir_wins() {
    let s = settings(OutputMode::Folder, Some("/out"));
    assert_eq!(
        export_target(Some("/picked"), &s, "/media/a.mp4").ok(),
        Some(ExportTarget::Chosen("/picked".into()))
    );
}

#[test]
fn folder_mode_uses_output_dir() {
    let s = settings(OutputMode::Folder, Some("/out"));
    assert_eq!(
        export_target(None, &s, "/media/a.mp4").ok(),
        Some(ExportTarget::Chosen("/out".into()))
    );
}

#[test]
fn folder_mode_without_dir_falls_back_to_source() {
    let s = settings(OutputMode::Folder, Some("  "));
    assert_eq!(
        export_target(Some(""), &s, "/media/a.mp4").ok(),
        Some(ExportTarget::SourceDir("/media".into()))
    );
}

#[test]
fn library_only_and_next_to_source_use_source_dir() {
    for mode in [OutputMode::LibraryOnly, OutputMode::NextToSource] {
        let s = settings(mode, Some("/out"));
        assert_eq!(
            export_target(None, &s, "/media/sub/a.mp4").ok(),
            Some(ExportTarget::SourceDir("/media/sub".into()))
        );
    }
}

#[test]
fn bare_file_name_has_no_source_dir() {
    let s = settings(OutputMode::LibraryOnly, None);
    assert!(export_target(None, &s, "a.mp4").is_err());
}

#[test]
fn export_options_accept_camel_case_and_take_the_locale() {
    let o: ExportOptionsArg =
        serde_json::from_str(r#"{"timestampsInText":true,"removeFillers":false}"#)
            .unwrap_or_default();
    let options = o.with_locale(Locale::Ru);
    assert!(options.timestamps_in_text);
    assert!(!options.remove_fillers);
    assert_eq!(options.locale, Locale::Ru);
}
