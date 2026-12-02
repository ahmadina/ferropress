//! Parse `taxonomy` and `term` (`contracts/query/tax.md`).

use cms_query::{Tax, TaxVar};

#[test]
fn missing_empty_and_zero_are_not_tax() {
    let missing = TaxVar::parse(None, None);
    assert_eq!(missing.taxonomy(), b"");
    assert_eq!(missing.term(), b"");
    assert_eq!(missing.kind(), Tax::None);
    assert!(!missing.is_tax());
    assert!(!TaxVar::parse(Some(b""), Some(b"jazz")).is_tax());
    assert!(!TaxVar::parse(Some(b"genre"), Some(b"")).is_tax());
    assert!(!TaxVar::parse(Some(b"0"), Some(b"jazz")).is_tax());
    assert!(!TaxVar::parse(Some(b"genre"), Some(b"0")).is_tax());
}

#[test]
fn one_key_is_not_tax() {
    assert!(!TaxVar::parse(Some(b"genre"), None).is_tax());
    assert!(!TaxVar::parse(None, Some(b"jazz")).is_tax());
}

#[test]
fn custom_pair_is_tax() {
    let parsed = TaxVar::parse(Some(b"genre"), Some(b"jazz"));
    assert_eq!(parsed.taxonomy(), b"genre");
    assert_eq!(parsed.term(), b"jazz");
    assert!(parsed.is_tax());
    assert!(!parsed.is_category());
    assert!(!parsed.is_tag());
    assert!(TaxVar::parse(Some(b"00"), Some(b"jazz")).is_tax());
    assert!(TaxVar::parse(Some(b"Category"), Some(b"news")).is_tax());
    assert!(TaxVar::parse(Some(b"genre"), Some(b" ")).is_tax());
}

#[test]
fn category_and_tag_are_not_tax() {
    let category = TaxVar::parse(Some(b"category"), Some(b"news"));
    assert!(category.is_category());
    assert!(!category.is_tax());
    assert!(!category.is_tag());
    let tag = TaxVar::parse(Some(b"post_tag"), Some(b"news"));
    assert!(tag.is_tag());
    assert!(!tag.is_tax());
    assert!(!tag.is_category());
}
