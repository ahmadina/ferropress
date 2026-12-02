//! Parse `post_parent` and parent lists (`contracts/query/parent-ids.md`).

use cms_query::ParentIds;

#[test]
fn numeric_parent_is_int() {
    let parsed = ParentIds::parse(Some(b"4"), &[], &[]);
    assert_eq!(parsed.parent(), Some(4));
    assert!(parsed.is_parent());
    assert_eq!(ParentIds::parse(Some(b"0"), &[], &[]).parent(), Some(0));
    assert!(ParentIds::parse(Some(b"0"), &[], &[]).is_parent());
    assert_eq!(ParentIds::parse(Some(b"-2"), &[], &[]).parent(), Some(-2));
}

#[test]
fn non_numeric_has_no_scalar() {
    assert!(ParentIds::parse(None, &[], &[]).parent().is_none());
    assert!(!ParentIds::parse(None, &[], &[]).is_parent());
    assert!(ParentIds::parse(Some(b""), &[], &[]).parent().is_none());
    assert!(ParentIds::parse(Some(b"4x"), &[], &[]).parent().is_none());
}

#[test]
fn in_and_not_in_match_post_ids() {
    let parsed = ParentIds::parse(None, &[b"3", b"1", b"1"], &[b"10", b"2", b"2"]);
    assert_eq!(parsed.in_ids(), b"1,3");
    assert_eq!(parsed.not_in(), b"10,2,2");
    assert!(parsed.is_in());
    assert!(parsed.is_not_in());
}
