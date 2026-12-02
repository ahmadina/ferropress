//! Parse `cat` (`contracts/query/category.md`).

use cms_query::CategoryVar;

#[test]
fn missing_empty_and_zero_are_not_category() {
    let missing = CategoryVar::parse(None);
    assert_eq!(missing.as_bytes(), b"");
    assert!(!missing.is_category());
    assert!(!CategoryVar::parse(Some(b"")).is_category());
    assert!(!CategoryVar::parse(Some(b"0")).is_category());
    assert!(!CategoryVar::parse(Some(b"abc")).is_category());
    assert_eq!(CategoryVar::parse(Some(b"00")).as_bytes(), b"0");
    assert!(!CategoryVar::parse(Some(b"00")).is_category());
}

#[test]
fn positive_id_is_category() {
    let parsed = CategoryVar::parse(Some(b"1"));
    assert_eq!(parsed.as_bytes(), b"1");
    assert!(parsed.is_category());
    assert!(CategoryVar::parse(Some(b"01")).is_category());
    assert_eq!(CategoryVar::parse(Some(b"01")).as_bytes(), b"1");
}

#[test]
fn negative_only_is_not_category() {
    assert!(!CategoryVar::parse(Some(b"-1")).is_category());
    assert_eq!(CategoryVar::parse(Some(b"-1")).as_bytes(), b"-1");
    let two = CategoryVar::parse(Some(b"-2,-3"));
    assert_eq!(two.as_bytes(), b"-3,-2");
    assert!(!two.is_category());
}

#[test]
fn mixed_list_sorts_and_is_category() {
    let parsed = CategoryVar::parse(Some(b"3,1,2"));
    assert_eq!(parsed.as_bytes(), b"1,2,3");
    assert!(parsed.is_category());
    let mixed = CategoryVar::parse(Some(b"1,-2"));
    assert_eq!(mixed.as_bytes(), b"-2,1");
    assert!(mixed.is_category());
    assert!(CategoryVar::parse(Some(b"0,1")).is_category());
    assert_eq!(CategoryVar::parse(Some(b"a1b,-2")).as_bytes(), b"-2,1");
}
