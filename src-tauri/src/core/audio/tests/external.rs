use std::path::PathBuf;

use crate::core::audio::external::{afconvert_found_no_audio, Tool};

#[test]
fn ffmpeg_never_reads_as_afconvert_no_audio() {
    let ffmpeg = Tool::Ffmpeg(PathBuf::from("ffmpeg"));
    assert!(!afconvert_found_no_audio(&ffmpeg, "('dta?')"));
}

#[cfg(target_os = "macos")]
#[test]
fn afconvert_dta_means_no_audio_but_typ_does_not() {
    let af = Tool::Afconvert(PathBuf::from("/usr/bin/afconvert"));
    assert!(afconvert_found_no_audio(&af, "Error: Couldn't open input file ('dta?')\n"));
    assert!(!afconvert_found_no_audio(&af, "Error: Couldn't open input file ('typ?')\n"));
}
