use std::fs;

use super::*;
use crate::core::types::{ExportFormat, OutputMode, Replacement, UiLanguage};

fn custom() -> Settings {
    Settings {
        model_id: "whisper-small".into(),
        language: "en".into(),
        ui_language: UiLanguage::En,
        output_mode: OutputMode::Folder,
        output_dir: Some("/tmp/out".into()),
        auto_export: vec![ExportFormat::Srt, ExportFormat::Docx],
        timestamps_in_text: false,
        remove_fillers: true,
        replacements: vec![Replacement {
            from: "ViteSt".into(),
            to: "Vitest".into(),
            whole_word: true,
            case_sensitive: false,
        }],
        skip_unchanged: false,
        auto_start: false,
        auto_update: false,
        theme: "dark".into(),
    }
}

#[test]
fn missing_file_gives_defaults_without_bak() {
    let tmp = tempfile::tempdir().unwrap();
    let p = default_path(tmp.path());
    assert_eq!(load(&p), Settings::default());
    assert!(!backup_path(&p).exists());
}

#[test]
fn save_then_load_roundtrip_as_pretty_camel_case() {
    let tmp = tempfile::tempdir().unwrap();
    let p = default_path(&tmp.path().join("nested/app"));
    save(&p, &custom()).unwrap();
    assert_eq!(load(&p), custom());
    let text = fs::read_to_string(&p).unwrap();
    assert!(text.contains("\n  \"modelId\": \"whisper-small\""));
    assert!(text.contains("\n  \"uiLanguage\": \"en\""));
    assert!(text.contains("\n  \"autoUpdate\": false"));
    save(&p, &Settings::default()).unwrap();
    assert_eq!(load(&p), Settings::default());
    assert_eq!(fs::read_dir(p.parent().unwrap()).unwrap().count(), 1);
}

#[test]
fn file_from_before_ui_language_and_auto_update_loads_with_their_defaults() {
    let tmp = tempfile::tempdir().unwrap();
    let p = default_path(tmp.path());
    let old = br#"{
  "modelId": "gigaam-v4",
  "language": "ru",
  "outputMode": "folder",
  "outputDir": "/Users/me/out",
  "autoExport": ["txt", "srt"],
  "timestampsInText": false,
  "removeFillers": true,
  "replacements": [],
  "skipUnchanged": true,
  "autoStart": false,
  "theme": "dark"
}"#;
    fs::write(&p, old).unwrap();
    let s = load(&p);
    assert_eq!(s.ui_language, UiLanguage::System);
    assert!(s.auto_update);
    assert_eq!(s.language, "ru");
    assert_eq!(s.output_mode, OutputMode::Folder);
    assert_eq!(s.auto_export, [ExportFormat::Txt, ExportFormat::Srt]);
    assert!(!s.auto_start);
    assert_eq!(fs::read(&p).unwrap(), old);
    assert!(!backup_path(&p).exists());
}

#[test]
fn unknown_ui_language_falls_back_and_keeps_the_rest() {
    let tmp = tempfile::tempdir().unwrap();
    let p = default_path(tmp.path());
    fs::write(&p, br#"{"uiLanguage":"de","autoUpdate":false,"theme":"light"}"#).unwrap();
    let s = load(&p);
    assert_eq!(s.ui_language, UiLanguage::System);
    assert!(!s.auto_update);
    assert_eq!(s.theme, "light");
    assert!(backup_path(&p).exists());
}

#[test]
fn corrupt_file_gives_defaults_and_bak_and_next_save_works() {
    let tmp = tempfile::tempdir().unwrap();
    let p = default_path(tmp.path());
    for junk in [&b"{not json"[..], b"", b"[1,2]", b"\xff\xfe"] {
        fs::write(&p, junk).unwrap();
        assert_eq!(load(&p), Settings::default());
        assert!(!p.exists());
        assert_eq!(fs::read(backup_path(&p)).unwrap(), junk);
    }
    save(&p, &custom()).unwrap();
    assert_eq!(load(&p), custom());
}

#[test]
fn unknown_fields_ignored_missing_fields_default() {
    let tmp = tempfile::tempdir().unwrap();
    let p = default_path(tmp.path());
    fs::write(&p, br#"{"theme":"light","futureOption":42,"nested":{"a":1}}"#).unwrap();
    let s = load(&p);
    assert_eq!(s.theme, "light");
    assert_eq!(s.model_id, Settings::default().model_id);
    assert!(p.exists());
    assert!(!backup_path(&p).exists());
}

#[test]
fn wrong_typed_field_keeps_the_rest_and_writes_them_back() {
    let tmp = tempfile::tempdir().unwrap();
    let p = default_path(tmp.path());
    let original =
        br#"{"theme":"dark","autoStart":"yes","outputMode":"nowhere","removeFillers":true}"#;
    fs::write(&p, original).unwrap();
    let s = load(&p);
    assert_eq!(s.theme, "dark");
    assert!(s.remove_fillers);
    assert_eq!(s.auto_start, Settings::default().auto_start);
    assert_eq!(s.output_mode, Settings::default().output_mode);
    assert!(p.exists());
    assert_eq!(load(&p), s);
    assert_eq!(fs::read(backup_path(&p)).unwrap(), original);
}

#[test]
fn salvage_with_nothing_to_keep_leaves_no_file() {
    let tmp = tempfile::tempdir().unwrap();
    let p = default_path(tmp.path());
    fs::write(&p, br#"{"autoStart":"yes"}"#).unwrap();
    assert_eq!(load(&p), Settings::default());
    assert!(!p.exists());
    assert!(backup_path(&p).exists());
}

#[test]
fn concurrent_saves_never_corrupt() {
    let tmp = tempfile::tempdir().unwrap();
    let p = default_path(tmp.path());
    let variants: Vec<Settings> = (0..8)
        .map(|i| Settings {
            theme: format!("theme-{i}"),
            replacements: (0..200)
                .map(|j| Replacement {
                    from: format!("from-{i}-{j}"),
                    to: format!("to-{j}"),
                    whole_word: true,
                    case_sensitive: false,
                })
                .collect(),
            ..Settings::default()
        })
        .collect();
    std::thread::scope(|scope| {
        for v in &variants {
            let p = &p;
            scope.spawn(move || {
                for _ in 0..20 {
                    save(p, v).unwrap();
                    // A broken file would be moved to .bak and load as defaults.
                    let got = load(p);
                    assert!(got.theme.starts_with("theme-"), "got {:?}", got.theme);
                }
            });
        }
    });
    let last = load(&p);
    assert!(variants.contains(&last));
    assert!(!backup_path(&p).exists());
    assert_eq!(fs::read_dir(tmp.path()).unwrap().count(), 1);
}
