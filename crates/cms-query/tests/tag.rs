//! Parse `tag`, `tag_id` and tag lists (`contracts/query/tag.md`).

use cms_query::{TagLists, TagSlugLists, TagVar};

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

#[test]
fn in_and_and_are_tag() {
    let inn = TagVar::parse_lists(None, None, TagLists::new().in_ids(&[b"3", b"1", b"1"]));
    assert_eq!(inn.in_ids(), b"1,3");
    assert!(inn.is_tag());
    assert!(TagVar::parse_lists(None, None, TagLists::new().in_ids(&[b"0"])).is_tag());
    let and_two = TagVar::parse_lists(None, None, TagLists::new().and_ids(&[b"2", b"1"]));
    assert_eq!(and_two.and_ids(), b"1,2");
    assert!(and_two.is_tag());
}

#[test]
fn not_in_is_not_tag() {
    let parsed = TagVar::parse_lists(None, None, TagLists::new().not_in(&[b"2", b"2"]));
    assert_eq!(parsed.not_in(), b"2");
    assert!(!parsed.is_tag());
}

#[test]
fn single_and_stays_on_and() {
    let parsed = TagVar::parse_lists(None, None, TagLists::new().and_ids(&[b"-5"]));
    assert_eq!(parsed.in_ids(), b"");
    assert_eq!(parsed.and_ids(), b"5");
    assert!(parsed.is_tag());
}

#[test]
fn slug_in_and_and_are_tag() {
    let inn = TagVar::parse_slugs(
        None,
        None,
        TagLists::new(),
        TagSlugLists::new().in_slugs(&[b"news", b"news", b"art"]),
    );
    assert_eq!(inn.slug_in(), b"art,news");
    assert!(inn.is_tag());
    let empty = TagVar::parse_slugs(
        None,
        None,
        TagLists::new(),
        TagSlugLists::new().in_slugs(&[b""]),
    );
    assert_eq!(empty.slug_in(), b"");
    assert!(empty.is_tag());
    let and_slugs = TagVar::parse_slugs(
        None,
        None,
        TagLists::new(),
        TagSlugLists::new().and_slugs(&[b"b", b"a"]),
    );
    assert_eq!(and_slugs.slug_and(), b"a,b");
    assert!(and_slugs.is_tag());
}
