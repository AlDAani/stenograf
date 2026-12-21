use std::path::Path;
use std::sync::mpsc;
use std::time::Duration;

use transcribe_cpp::CancelToken;

use crate::core::cancel::CancelFlag;
use crate::core::engine::run::with_cancel_watcher;
use crate::core::engine::Engine;
use crate::core::error::AppError;
use crate::core::types::{ModelInfo, Pcm16k};

#[test]
fn missing_model_file_is_reported() {
    let info = ModelInfo {
        id: "gigaam-v4".into(),
        name: "GigaAM-v4".into(),
        languages: vec!["ru".into()],
        file_name: "g4.gguf".into(),
        url: String::new(),
        sha256: String::new(),
        size_bytes: 0,
        recommended: true,
    };
    let r = Engine::new().transcribe(
        &info,
        Path::new("/nonexistent/stenograf/model.gguf"),
        &Pcm16k { samples: vec![0.0; 16_000] },
        "auto",
        &CancelFlag::new(),
        &mut |_| {},
    );
    assert!(matches!(r, Err(AppError::ModelMissing(_))));
}

#[test]
fn canceled_flag_trips_the_native_token() {
    let cancel = CancelFlag::new();
    let token = CancelToken::new();
    with_cancel_watcher(&cancel, &token, || {
        cancel.cancel();
        let deadline = std::time::Instant::now() + Duration::from_secs(5);
        while !token.is_cancelled() && std::time::Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(5));
        }
    });
    assert!(token.is_cancelled());
}

#[test]
fn panic_in_body_stops_the_watcher() {
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let r = std::panic::catch_unwind(|| {
            with_cancel_watcher(&CancelFlag::new(), &CancelToken::new(), || {
                panic!("progress callback failed")
            })
        });
        let _ = tx.send(r.is_err());
    });
    let caught =
        rx.recv_timeout(Duration::from_secs(5)).expect("scope hung waiting on the watcher");
    assert!(caught);
}
