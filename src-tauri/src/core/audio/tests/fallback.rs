use crate::core::audio::fallback::with_reason;
use crate::core::error::AppError;

#[test]
fn reason_prefixes_converter_detail() {
    let e = with_reason(
        "unknown audio codec",
        AppError::UnsupportedAudio("afconvert: ('typ?')".into()),
    );
    assert!(
        matches!(&e, AppError::UnsupportedAudio(d) if d == "unknown audio codec; afconvert: ('typ?')"),
        "{e:?}"
    );
    let e =
        with_reason("codec not supported", AppError::Decode("ffmpeg: Invalid data found".into()));
    assert!(
        matches!(&e, AppError::Decode(d) if d == "codec not supported; ffmpeg: Invalid data found"),
        "{e:?}"
    );
}

#[test]
fn missing_converter_keeps_only_the_reason() {
    let e = with_reason("no decodable audio track", AppError::UnsupportedAudio(String::new()));
    assert!(
        matches!(&e, AppError::UnsupportedAudio(d) if d == "no decodable audio track"),
        "{e:?}"
    );
}

#[test]
fn final_errors_pass_through_unchanged() {
    assert!(matches!(with_reason("x", AppError::NoAudioTrack), AppError::NoAudioTrack));
    assert!(matches!(with_reason("x", AppError::Canceled), AppError::Canceled));
}
