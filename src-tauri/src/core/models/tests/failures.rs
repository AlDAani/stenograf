use std::time::{Duration, Instant};

use crate::core::cancel::CancelFlag;
use crate::core::error::AppError;

use super::super::download::limits::{MAX_RETRIES, RESPONSE_TIMEOUT};
use super::fixtures::{body, fake_info, recorder, sha_hex, store};
use super::server::{serve, Behavior};

#[tokio::test]
async fn checksum_mismatch_deletes_part() {
    let data = body(100_000);
    let server = serve(data.clone(), Behavior { ranges: true, ..Default::default() });
    let (_tmp, store) = store();
    let mut info = fake_info(format!("{}/file", server.base), &data);
    info.sha256 = sha_hex(b"something else");
    let (_events, on_progress) = recorder();

    let err = store.download(&info, &CancelFlag::new(), &on_progress).await;

    assert!(matches!(err, Err(AppError::Checksum)), "{err:?}");
    assert!(!store.part_path(&info).exists());
    assert!(!store.path_of(&info).exists());
}

#[tokio::test]
async fn not_found_fails_without_retries() {
    let data = body(10);
    let server = serve(data.clone(), Behavior { not_found: true, ..Default::default() });
    let (_tmp, store) = store();
    let info = fake_info(format!("{}/file", server.base), &data);
    let (_events, on_progress) = recorder();

    let err = store.download(&info, &CancelFlag::new(), &on_progress).await;
    assert!(matches!(err, Err(AppError::Download(ref m)) if m == "HTTP 404"), "{err:?}");
}

#[tokio::test]
async fn silent_server_is_retried_then_fails() {
    let data = body(1_000);
    let server = serve(data.clone(), Behavior { silent: true, ..Default::default() });
    let (_tmp, store) = store();
    let info = fake_info(format!("{}/file", server.base), &data);
    let (_events, on_progress) = recorder();

    let started = Instant::now();
    let err = tokio::time::timeout(
        Duration::from_secs(30),
        store.download(&info, &CancelFlag::new(), &on_progress),
    )
    .await
    .expect("download must not hang");
    assert!(
        matches!(err, Err(AppError::Download(ref m)) if m == "server not responding"),
        "{err:?}"
    );
    assert_eq!(server.ranges().len(), MAX_RETRIES as usize + 1);
    assert!(started.elapsed() < RESPONSE_TIMEOUT * (MAX_RETRIES + 2));
}

#[tokio::test]
async fn unreachable_server_fails_with_download_error() {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("bind");
    let addr = listener.local_addr().expect("addr");
    drop(listener);
    let data = body(10);
    let (_tmp, store) = store();
    let info = fake_info(format!("http://{addr}/file"), &data);
    let (_events, on_progress) = recorder();

    let err = store.download(&info, &CancelFlag::new(), &on_progress).await;
    assert!(matches!(err, Err(AppError::Download(_))), "{err:?}");
    assert!(!store.is_installed(&info));
}
