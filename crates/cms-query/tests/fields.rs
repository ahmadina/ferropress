//! Parse `fields` (`contracts/query/fields.md`).

use cms_query::FieldVar;

#[test]
fn empty_becomes_all_and_full_row() {
    let missing = FieldVar::parse(None);
    assert!(missing.is_row());
    assert_eq!(missing.as_bytes(), b"all");
    let empty = FieldVar::parse(Some(b""));
    assert!(empty.is_row());
    assert_eq!(empty.as_bytes(), b"all");
}

#[test]
fn ids_selects_the_id() {
    let parsed = FieldVar::parse(Some(b"ids"));
    assert!(parsed.is_id());
    assert!(!parsed.is_id_parent());
    assert!(!parsed.is_row());
    assert_eq!(parsed.as_bytes(), b"ids");
}

#[test]
fn id_parent_selects_id_and_parent() {
    let parsed = FieldVar::parse(Some(b"id=>parent"));
    assert!(parsed.is_id_parent());
    assert!(!parsed.is_id());
    assert!(!parsed.is_row());
    assert_eq!(parsed.as_bytes(), b"id=>parent");
}

#[test]
fn unknown_stays_and_selects_the_row() {
    let other = FieldVar::parse(Some(b"IDS"));
    assert!(other.is_row());
    assert_eq!(other.as_bytes(), b"IDS");
    assert_eq!(FieldVar::parse(Some(b"all")).as_bytes(), b"all");
    assert!(FieldVar::parse(Some(b"all")).is_row());
}
