//! Parse `tag` and `tag_id` (`contracts/query/tag.md`).

use cms_query::TagVar;

#[test]
fn missing_empty_are_not_tag() {
    let missing = TagVar::parse(None, None);
    assert_eq!(missing.as_bytes(), b"");
    assert_eq!(missing.id(), b"");
    assert!(!missing.is_tag());
    assert!(!TagVar::parse(Some(b""), None).is_tag());
}

#[test]
fn zero_slug_is_tag() {
    let parsed = TagVar::parse(Some(b"0"), None);
    assert_eq!(parsed.as_bytes(), b"0");
    assert!(parsed.is_tag());
    assert!(TagVar::parse(Some(b"news"), None).is_tag());
    assert!(TagVar::parse(Some(b" "), None).is_tag());
}

#[test]
fn empty_tag_id_is_not_tag() {
    assert!(!TagVar::parse(None, Some(b"")).is_tag());
    assert!(!TagVar::parse(None, Some(b"0")).is_tag());
    assert_eq!(TagVar::parse(None, Some(b"0")).id(), b"");
}

#[test]
fn nonzero_tag_id_is_tag() {
    let parsed = TagVar::parse(None, Some(b"4"));
    assert_eq!(parsed.id(), b"4");
    assert!(parsed.is_tag());
    assert!(TagVar::parse(None, Some(b"00")).is_tag());
    assert_eq!(TagVar::parse(None, Some(b"00")).id(), b"0");
    assert!(TagVar::parse(None, Some(b"-4")).is_tag());
    assert_eq!(TagVar::parse(None, Some(b"-4")).id(), b"4");
    assert!(TagVar::parse(None, Some(b"abc")).is_tag());
    assert_eq!(TagVar::parse(None, Some(b"abc")).id(), b"0");
}
