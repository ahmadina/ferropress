//! Parse `post_name__in` (`contracts/query/post-names.md`).

use cms_query::PostNames;

#[test]
fn empty_list_stays_empty() {
    let parsed = PostNames::parse(&[]);
    assert_eq!(parsed.as_bytes(), b"");
    assert!(!parsed.is_in());
}

#[test]
fn names_are_unique_and_sorted() {
    let parsed = PostNames::parse(&[b"zeta", b"alpha", b"alpha"]);
    assert_eq!(parsed.as_bytes(), b"alpha,zeta");
    assert!(parsed.is_in());
    assert_eq!(PostNames::parse(&[b"b", b"a"]).as_ref(), b"a,b");
}
