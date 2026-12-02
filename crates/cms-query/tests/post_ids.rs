//! Parse `post__in` and `post__not_in` (`contracts/query/post-ids.md`).

use cms_query::PostIds;

#[test]
fn empty_lists_stay_empty() {
    let parsed = PostIds::parse(&[], &[]);
    assert_eq!(parsed.in_ids(), b"");
    assert_eq!(parsed.not_in(), b"");
    assert!(!parsed.is_in());
    assert!(!parsed.is_not_in());
}

#[test]
fn in_ids_are_absint_unique_sorted() {
    let parsed = PostIds::parse(&[b"3", b"1", b"1", b"-2"], &[]);
    assert_eq!(parsed.in_ids(), b"1,2,3");
    assert!(parsed.is_in());
    assert_eq!(PostIds::parse(&[b"0"], &[]).in_ids(), b"0");
    assert!(PostIds::parse(&[b"0"], &[]).is_in());
}

#[test]
fn not_in_sorts_raw_then_absint() {
    let parsed = PostIds::parse(&[], &[b"10", b"2", b"2"]);
    assert_eq!(parsed.not_in(), b"10,2,2");
    assert!(parsed.is_not_in());
    let both = PostIds::parse(&[b"4"], &[b"9", b"1"]);
    assert_eq!(both.in_ids(), b"4");
    assert_eq!(both.not_in(), b"1,9");
}
