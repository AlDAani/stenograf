//! `STENOGRAF_TEST_MEDIA=/path/to/file.mp4 cargo test --lib
//! core::audio::tests::real_media -- --ignored --nocapture`

use std::path::PathBuf;
use std::time::{Duration, Instant};

use crate::core::audio::{decode_file, probe_duration_ms};
use crate::core::cancel::CancelFlag;
use crate::core::error::AppError;

#[test]
#[ignore]
fn real_mp4() {
    let Some(p) = std::env::var_os("STENOGRAF_TEST_MEDIA").map(PathBuf::from) else {
        println!("STENOGRAF_TEST_MEDIA is not set; skipping");
        return;
    };
    let probe = probe_duration_ms(&p);
    let started = Instant::now();
    let mut ticks = 0usize;
    let pcm = decode_file(&p, &CancelFlag::new(), &mut |_| ticks += 1).expect("decode");
    let wall = started.elapsed();
    let secs = pcm.samples.len() as f64 / 16_000.0;
    println!(
        "probe {:?} ms, decoded {:.3} s ({} samples), wall {:.2} s, progress calls {ticks}",
        probe,
        secs,
        pcm.samples.len(),
        wall.as_secs_f64()
    );
    let probe_ms = probe.expect("probe duration");
    let expected = probe_ms as f64 / 1000.0 * 16_000.0;
    let err = (pcm.samples.len() as f64 - expected).abs() / expected;
    assert!(err < 0.002, "length off by {:.4}%", err * 100.0);

    // A release build decodes a 13-minute AAC file in under a second, so the
    // flag is set 200 ms into a second decode.
    let cancel = CancelFlag::new();
    let flag = cancel.clone();
    let canceler = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(200));
        flag.cancel();
        Instant::now()
    });
    let r = decode_file(&p, &cancel, &mut |_| {});
    let returned = Instant::now();
    let canceled_at = canceler.join().expect("canceler thread");
    let latency = returned.saturating_duration_since(canceled_at);
    println!("cancel latency {:.1} ms", latency.as_secs_f64() * 1000.0);
    assert!(matches!(r, Err(AppError::Canceled)));
    assert!(latency < Duration::from_millis(150));
}
