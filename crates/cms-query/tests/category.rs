//! Parse `cat` and `category_name` (`contracts/query/category.md`).

use cms_query::{CategoryLists, CategoryVar};

#[test]
fn missing_empty_and_zero_are_not_category() {
    let missing = CategoryVar::parse(None, None);
    assert_eq!(missing.as_bytes(), b"");
    assert_eq!(missing.name(), b"");
    assert!(!missing.is_category());
    assert!(!CategoryVar::parse(Some(b""), None).is_category());
    assert!(!CategoryVar::parse(Some(b"0"), None).is_category());
    assert!(!CategoryVar::parse(Some(b"abc"), None).is_category());
    assert_eq!(CategoryVar::parse(Some(b"00"), None).as_bytes(), b"0");
    assert!(!CategoryVar::parse(Some(b"00"), None).is_category());
}

#[test]
fn positive_id_is_category() {
    let parsed = CategoryVar::parse(Some(b"1"), None);
    assert_eq!(parsed.as_bytes(), b"1");
    assert!(parsed.is_category());
    assert!(CategoryVar::parse(Some(b"01"), None).is_category());
    assert_eq!(CategoryVar::parse(Some(b"01"), None).as_bytes(), b"1");
}

#[test]
fn negative_only_is_not_category() {
    assert!(!CategoryVar::parse(Some(b"-1"), None).is_category());
    assert_eq!(CategoryVar::parse(Some(b"-1"), None).as_bytes(), b"-1");
    let two = CategoryVar::parse(Some(b"-2,-3"), None);
    assert_eq!(two.as_bytes(), b"-3,-2");
    assert!(!two.is_category());
}

#[test]
fn mixed_list_sorts_and_is_category() {
    let parsed = CategoryVar::parse(Some(b"3,1,2"), None);
    assert_eq!(parsed.as_bytes(), b"1,2,3");
    assert!(parsed.is_category());
    let mixed = CategoryVar::parse(Some(b"1,-2"), None);
    assert_eq!(mixed.as_bytes(), b"-2,1");
    assert!(mixed.is_category());
    assert!(CategoryVar::parse(Some(b"0,1"), None).is_category());
    assert_eq!(
        CategoryVar::parse(Some(b"a1b,-2"), None).as_bytes(),
        b"-2,1"
    );
}

#[test]
fn zero_name_is_not_category() {
    assert!(!CategoryVar::parse(None, Some(b"")).is_category());
    assert!(!CategoryVar::parse(None, Some(b"0")).is_category());
    assert_eq!(CategoryVar::parse(None, Some(b"0")).name(), b"0");
}

#[test]
fn nonempty_name_is_category() {
    let parsed = CategoryVar::parse(None, Some(b"news"));
    assert_eq!(parsed.name(), b"news");
    assert!(parsed.is_category());
    assert!(CategoryVar::parse(None, Some(b"00")).is_category());
    assert!(CategoryVar::parse(None, Some(b" ")).is_category());
    let mixed = CategoryVar::parse(Some(b"-1"), Some(b" news "));
    assert_eq!(mixed.as_bytes(), b"-1");
    assert_eq!(mixed.name(), b" news ");
    assert!(mixed.is_category());
}

#[test]
fn hierarchical_name_uses_last_segment() {
    let parsed = CategoryVar::parse(None, Some(b"news/child"));
    assert_eq!(parsed.name(), b"child");
    assert!(parsed.is_category());
    let zero_leaf = CategoryVar::parse(None, Some(b"news/0"));
    assert_eq!(zero_leaf.name(), b"0");
    assert!(zero_leaf.is_category());
    assert_eq!(CategoryVar::parse(None, Some(b"0")).name(), b"0");
    assert!(!CategoryVar::parse(None, Some(b"0")).is_category());
}

#[test]
fn in_and_and_are_category() {
    let inn =
        CategoryVar::parse_lists(None, None, CategoryLists::new().in_ids(&[b"3", b"1", b"1"]));
    assert_eq!(inn.in_ids(), b"1,3");
    assert!(inn.is_category());
    assert!(
        CategoryVar::parse_lists(None, None, CategoryLists::new().in_ids(&[b"0"])).is_category()
    );
    let and_two = CategoryVar::parse_lists(None, None, CategoryLists::new().and_ids(&[b"2", b"1"]));
    assert_eq!(and_two.and_ids(), b"1,2");
    assert!(and_two.is_category());
}

#[test]
fn not_in_is_not_category() {
    let parsed = CategoryVar::parse_lists(None, None, CategoryLists::new().not_in(&[b"2", b"2"]));
    assert_eq!(parsed.not_in(), b"2");
    assert!(!parsed.is_category());
}

#[test]
fn single_and_moves_onto_in() {
    let parsed = CategoryVar::parse_lists(None, None, CategoryLists::new().and_ids(&[b"-5"]));
    assert_eq!(parsed.in_ids(), b"5");
    assert_eq!(parsed.and_ids(), b"");
    assert!(parsed.is_category());
}
