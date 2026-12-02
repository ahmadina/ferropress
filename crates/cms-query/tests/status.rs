//! Parse `post_status` (`contracts/query/status.md`).

use cms_query::StatusVar;

#[test]
fn missing_empty_and_zero() {
    assert_eq!(StatusVar::parse(None).as_bytes(), b"");
    assert_eq!(StatusVar::parse(Some(b"")).as_bytes(), b"");
    assert_eq!(StatusVar::parse(Some(b"0")).as_bytes(), b"0");
    assert_eq!(StatusVar::parse_list(&[]).as_bytes(), b"");
}

#[test]
fn scalar_keeps_status_bytes() {
    assert_eq!(StatusVar::parse(Some(b"publish")).as_bytes(), b"publish");
    assert_eq!(StatusVar::parse(Some(b"Publish")).as_bytes(), b"ublish");
    assert_eq!(
        StatusVar::parse(Some(b"publish, draft")).as_bytes(),
        b"publish,draft"
    );
    assert_eq!(StatusVar::parse(Some(b"00")).as_bytes(), b"00");
}

#[test]
fn list_is_sanitized_unique_sorted() {
    let list = StatusVar::parse_list(&[b"Draft", b"publish", b"draft"]);
    assert_eq!(list.as_bytes(), b"draft,publish");
    assert_eq!(StatusVar::parse_list(&[b"!!!"]).as_bytes(), b"");
    assert_eq!(
        StatusVar::parse_list(&[b"future", b"private"]).as_ref(),
        b"future,private"
    );
}
