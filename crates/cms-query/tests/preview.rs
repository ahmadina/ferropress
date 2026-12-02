//! Parse the `preview` query var (`contracts/query/preview.md`).

use cms_query::PreviewVar;

#[test]
fn missing_empty_are_not_preview() {
    let missing = PreviewVar::parse(None);
    assert_eq!(missing.as_bytes(), b"");
    assert!(!missing.is_preview());
    let empty = PreviewVar::parse(Some(b""));
    assert_eq!(empty.as_bytes(), b"");
    assert!(!empty.is_preview());
}

#[test]
fn zero_bytes_are_preview() {
    let parsed = PreviewVar::parse(Some(b"0"));
    assert_eq!(parsed.as_bytes(), b"0");
    assert!(parsed.is_preview());
}

#[test]
fn bytes_are_kept_without_trim() {
    let parsed = PreviewVar::parse(Some(b" true "));
    assert_eq!(parsed.as_bytes(), b" true ");
    assert!(parsed.is_preview());
    assert!(PreviewVar::parse(Some(b"true")).is_preview());
}
