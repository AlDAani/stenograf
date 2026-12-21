use crate::core::cancel::CancelFlag;
use crate::core::types::DownloadProgress;

use super::super::catalog;
use super::fixtures::{body, fake_info, recorder, store};
use super::server::{serve, Behavior};

fn with_ranges() -> Behavior {
    Behavior { ranges: true, ..Default::default() }
}

#[tokio::test]
async fn full_download_follows_redirect_and_reports_stages() {
    let data = body(300_000);
    let server = serve(data.clone(), with_ranges());
    let (_tmp, store) = store();
    let info = fake_info(format!("{}/redirect", server.base), &data);
    let (events, on_progress) = recorder();

    assert!(!store.is_installed(&info));
    let path = store.download(&info, &CancelFlag::new(), &on_progress).await.expect("download");

    assert_eq!(std::fs::read(&path).expect("read"), data);
    assert!(store.is_installed(&info));
    assert!(!store.part_path(&info).exists());
    let events = events.lock().expect("lock");
    let stages: Vec<&str> = events.iter().map(|e| e.stage.as_str()).collect();
    assert_eq!(stages.first(), Some(&"downloading"));
    assert_eq!(&stages[stages.len() - 2..], ["verifying", "done"]);
    assert_eq!(events.last().map(|e| e.received_bytes), Some(data.len() as u64));
    assert_eq!(server.ranges(), [None]);

    store.delete(&info).expect("delete");
    assert!(!store.is_installed(&info));
    assert_eq!(store.states().len(), catalog().len());
}

#[tokio::test]
async fn installed_model_reports_done_without_a_request() {
    let data = body(1_000);
    let server = serve(data.clone(), with_ranges());
    let (_tmp, store) = store();
    let info = fake_info(format!("{}/file", server.base), &data);
    std::fs::write(store.path_of(&info), &data).expect("write model");
    let (events, on_progress) = recorder();

    store.download(&info, &CancelFlag::new(), &on_progress).await.expect("download");

    let stages: Vec<String> =
        events.lock().expect("lock").iter().map(|e| e.stage.clone()).collect();
    assert_eq!(stages, ["done"]);
    assert!(server.ranges().is_empty());
}

#[tokio::test]
async fn resumes_existing_part_with_range() {
    let data = body(200_000);
    let server = serve(data.clone(), with_ranges());
    let (_tmp, store) = store();
    let info = fake_info(format!("{}/file", server.base), &data);
    std::fs::write(store.part_path(&info), &data[..70_000]).expect("write part");
    let (_events, on_progress) = recorder();

    let path = store.download(&info, &CancelFlag::new(), &on_progress).await.expect("download");

    assert_eq!(std::fs::read(path).expect("read"), data);
    assert_eq!(server.ranges(), [Some("bytes=70000-".to_string())]);
}

#[tokio::test]
async fn restarts_from_zero_when_server_ignores_range() {
    let data = body(150_000);
    let server = serve(data.clone(), Behavior::default());
    let (_tmp, store) = store();
    let info = fake_info(format!("{}/file", server.base), &data);
    std::fs::write(store.part_path(&info), vec![0xAAu8; 50_000]).expect("write part");
    let (_events, on_progress) = recorder();

    let path = store.download(&info, &CancelFlag::new(), &on_progress).await.expect("download");

    assert_eq!(std::fs::read(path).expect("read"), data);
    assert_eq!(server.ranges(), [Some("bytes=50000-".to_string())]);
}

#[tokio::test]
async fn retries_and_resumes_after_dropped_connection() {
    let data = body(400_000);
    let server = serve(data.clone(), Behavior { cut_first: true, ..with_ranges() });
    let (_tmp, store) = store();
    let info = fake_info(format!("{}/file", server.base), &data);
    let (_events, on_progress) = recorder();

    let path = store.download(&info, &CancelFlag::new(), &on_progress).await.expect("download");

    assert_eq!(std::fs::read(path).expect("read"), data);
    assert_eq!(server.ranges(), [None, Some("bytes=200000-".to_string())]);
}

#[tokio::test]
async fn cancel_keeps_part_and_resume_finishes_with_throttled_progress() {
    let data = body(1_000_000);
    let server = serve(data.clone(), Behavior { slow: true, ..with_ranges() });
    let (_tmp, store) = store();
    let info = fake_info(format!("{}/file", server.base), &data);

    let cancel = CancelFlag::new();
    let trigger = cancel.clone();
    let cancel_on_bytes = move |p: DownloadProgress| {
        if p.received_bytes > 0 {
            trigger.cancel();
        }
    };
    let err = store.download(&info, &cancel, &cancel_on_bytes).await;
    assert!(matches!(err, Err(crate::core::error::AppError::Canceled)), "{err:?}");
    let kept = std::fs::metadata(store.part_path(&info)).expect("part kept").len();
    assert!(kept > 0 && kept < data.len() as u64, "kept {kept}");
    assert!(!store.is_installed(&info));

    let (events, on_progress) = recorder();
    let path = store.download(&info, &CancelFlag::new(), &on_progress).await.expect("resume");
    assert_eq!(std::fs::read(path).expect("read"), data);
    assert_eq!(server.ranges().last().cloned().flatten(), Some(format!("bytes={kept}-")));
    let events = events.lock().expect("lock");
    // Unthrottled this would be one event per 8 KiB piece (~122).
    assert!(events.len() < 100, "{} events", events.len());
    assert!(events.iter().any(|e| e.stage == "downloading" && e.speed_bps > 0.0));
}

async fn portal_page_then_real_file(content_type: &'static str) {
    let data = body(120_000);
    let server =
        serve(data.clone(), Behavior { portal_first: Some(content_type), ..with_ranges() });
    let (_tmp, store) = store();
    let info = fake_info(format!("{}/file", server.base), &data);
    let (_events, on_progress) = recorder();

    let path = store.download(&info, &CancelFlag::new(), &on_progress).await.expect("download");

    assert_eq!(std::fs::read(path).expect("read"), data);
    assert_eq!(server.ranges(), [None, None]);
}

#[tokio::test]
async fn html_portal_page_is_not_kept() {
    portal_page_then_real_file("text/html; charset=utf-8").await;
}

#[tokio::test]
async fn wrong_length_body_is_not_kept() {
    portal_page_then_real_file("application/octet-stream").await;
}

#[tokio::test]
async fn part_never_grows_past_model_size() {
    let data = body(80_000);
    let server = serve(data.clone(), Behavior { overflow: true, ..Default::default() });
    let (_tmp, store) = store();
    let info = fake_info(format!("{}/file", server.base), &data);
    let (_events, on_progress) = recorder();

    let path = store.download(&info, &CancelFlag::new(), &on_progress).await.expect("download");
    assert_eq!(std::fs::read(path).expect("read"), data);
}
