use super::http::{parse_content_range, ContentRange};

#[test]
fn parses_content_range() {
    let r = |start, end, total| Some(ContentRange { start, end, total });
    assert_eq!(parse_content_range("bytes 100-999/1000"), r(100, 999, Some(1000)));
    assert_eq!(parse_content_range("bytes 0-0/*"), r(0, 0, None));
    assert_eq!(parse_content_range("items 1-2/3"), None);
    assert_eq!(parse_content_range("bytes 5-2/10"), None);
    assert_eq!(parse_content_range("bytes 1-2"), None);
}
