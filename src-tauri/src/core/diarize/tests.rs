use std::path::PathBuf;
use std::time::Instant;

use super::turns::{tidy, RawTurn};
use super::*;

fn raw(speaker_id: i32, start_ms: Ms, end_ms: Ms) -> RawTurn {
    RawTurn { speaker_id, start_ms, end_ms }
}

fn turn(speaker: u32, start_ms: Ms, end_ms: Ms) -> Turn {
    Turn { speaker, start_ms, end_ms }
}

fn seg(start_ms: Ms, end_ms: Ms, speaker: Option<&str>) -> Segment {
    Segment { start_ms, end_ms, text: String::new(), speaker: speaker.map(String::from) }
}

#[test]
fn tidy_numbers_speakers_by_first_appearance() {
    let out = tidy(vec![raw(3, 5_000, 6_000), raw(2, 0, 1_000), raw(3, 2_000, 3_000)]);
    assert_eq!(out, vec![turn(1, 0, 1_000), turn(2, 2_000, 3_000), turn(2, 5_000, 6_000)]);
}

#[test]
fn tidy_merges_short_gaps_of_one_speaker_only() {
    let out = tidy(vec![
        raw(1, 0, 1_000),
        raw(1, 1_299, 2_000),
        raw(1, 2_300, 3_000),
        raw(2, 3_100, 4_000),
    ]);
    assert_eq!(out, vec![turn(1, 0, 2_000), turn(1, 2_300, 3_000), turn(2, 3_100, 4_000)]);
}

#[test]
fn tidy_drops_blips_and_renumbers_without_holes() {
    let out = tidy(vec![
        raw(4, 0, 150),
        raw(2, 1_000, 2_000),
        raw(1, 2_000, 2_199),
        raw(1, 3_000, 3_200),
        raw(3, 4_000, 3_500),
    ]);
    assert_eq!(out, vec![turn(1, 1_000, 2_000), turn(2, 3_000, 3_200)]);
}

#[test]
fn tidy_merges_blips_into_a_long_turn_before_dropping() {
    let out = tidy(vec![raw(1, 0, 100), raw(1, 250, 350)]);
    assert_eq!(out, vec![turn(1, 0, 350)]);
}

#[test]
fn assign_picks_the_largest_overlap_and_counts_speakers() {
    let turns = [turn(1, 0, 4_000), turn(2, 3_000, 9_000), turn(3, 20_000, 21_000)];
    let mut segs = vec![
        seg(0, 3_500, Some("them")),
        seg(3_200, 6_000, None),
        seg(10_000, 11_000, Some("them")),
        seg(0, 9_000, Some("me")),
        seg(1_000, 2_000, Some("them:9")),
    ];
    assert_eq!(assign(&mut segs, &turns), 2);
    let speakers: Vec<_> = segs.iter().map(|s| s.speaker.as_deref()).collect();
    assert_eq!(
        speakers,
        vec![Some("them:1"), Some("them:2"), Some("them"), Some("me"), Some("them:9"),]
    );
}

#[test]
fn assign_numbers_speakers_by_first_use_without_gaps() {
    let turns = [turn(1, 0, 1_000), turn(2, 1_000, 2_000), turn(3, 2_000, 3_000)];
    let mut segs = vec![seg(2_000, 3_000, Some("them")), seg(0, 1_000, Some("them"))];
    assert_eq!(assign(&mut segs, &turns), 2);
    let speakers: Vec<_> = segs.iter().map(|s| s.speaker.as_deref()).collect();
    assert_eq!(speakers, vec![Some("them:1"), Some("them:2")]);
}

#[test]
fn assign_without_turns_changes_nothing() {
    let mut segs = vec![seg(0, 1_000, Some("them")), seg(1_000, 2_000, None)];
    assert_eq!(assign(&mut segs, &[]), 0);
    assert_eq!(segs[0].speaker.as_deref(), Some("them"));
    assert_eq!(segs[1].speaker, None);
}

#[test]
fn model_info_points_at_the_q8_gguf() {
    let info = model_info();
    assert!(info.url.ends_with(&info.file_name));
    assert_eq!(info.sha256.len(), 64);
}

fn read_wav_16k_mono(path: &std::path::Path) -> Pcm16k {
    let bytes = std::fs::read(path).expect("read wav");
    let mut i = 12;
    let mut samples = Vec::new();
    while i + 8 <= bytes.len() {
        let id = &bytes[i..i + 4];
        let len = u32::from_le_bytes(bytes[i + 4..i + 8].try_into().unwrap()) as usize;
        let body = &bytes[i + 8..(i + 8 + len).min(bytes.len())];
        if id == b"fmt " {
            let channels = u16::from_le_bytes([body[2], body[3]]);
            let rate = u32::from_le_bytes(body[4..8].try_into().unwrap());
            let bits = u16::from_le_bytes([body[14], body[15]]);
            assert_eq!((channels, rate, bits), (1, 16_000, 16), "need 16 kHz mono s16 wav");
        } else if id == b"data" {
            samples = body
                .chunks_exact(2)
                .map(|c| i16::from_le_bytes([c[0], c[1]]) as f32 / 32768.0)
                .collect();
        }
        i += 8 + len + (len & 1);
    }
    Pcm16k { samples }
}

#[test]
#[ignore]
fn diarize_real_recording() {
    let (Some(model), Some(wav)) =
        (std::env::var_os("STENOGRAF_DIARIZE_MODEL"), std::env::var_os("STENOGRAF_DIARIZE_WAV"))
    else {
        eprintln!("skipped: set STENOGRAF_DIARIZE_MODEL and STENOGRAF_DIARIZE_WAV");
        return;
    };
    let pcm = read_wav_16k_mono(&PathBuf::from(wav));
    let started = Instant::now();
    let turns = diarize(&pcm, &PathBuf::from(model)).expect("diarize");
    let wall = started.elapsed();

    let mut talk: std::collections::BTreeMap<u32, Ms> = Default::default();
    for t in &turns {
        *talk.entry(t.speaker).or_default() += t.end_ms - t.start_ms;
    }
    println!(
        "audio {:.1}s, wall {:.2}s, turns {}, speakers {}",
        pcm.duration_ms() as f64 / 1000.0,
        wall.as_secs_f64(),
        turns.len(),
        talk.len()
    );
    for (speaker, ms) in &talk {
        println!("speaker {speaker}: {:.1}s", *ms as f64 / 1000.0);
    }
    for t in turns.iter().take(10) {
        println!("{:>8} - {:>8} ms  speaker {}", t.start_ms, t.end_ms, t.speaker);
    }

    let started = Instant::now();
    diarize(&pcm, &PathBuf::from(std::env::var_os("STENOGRAF_DIARIZE_MODEL").unwrap())).unwrap();
    println!("second run wall {:.2}s", started.elapsed().as_secs_f64());
}
