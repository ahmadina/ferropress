//! Parse `author__in` and `author__not_in` (`contracts/query/author-ids.md`).

use cms_query::{AuthorLists, AuthorVar};

#[test]
fn empty_lists_stay_empty() {
    let parsed = AuthorVar::parse(None, None);
    assert_eq!(parsed.in_ids(), b"");
    assert_eq!(parsed.not_in(), b"");
    assert_eq!(AuthorVar::parse(Some(b"0"), None).in_ids(), b"");
}

#[test]
fn author_string_splits_into_lists() {
    let parsed = AuthorVar::parse(Some(b"1,-2"), None);
    assert_eq!(parsed.in_ids(), b"1");
    assert_eq!(parsed.not_in(), b"2");
    let spaced = AuthorVar::parse(Some(b"3, 1, 3"), None);
    assert_eq!(spaced.in_ids(), b"1,3");
    assert_eq!(spaced.not_in(), b"");
}

#[test]
fn explicit_lists_are_absint_unique_sorted() {
    let parsed = AuthorVar::parse_lists(
        None,
        None,
        AuthorLists::new()
            .in_ids(&[b"3", b"1", b"1"])
            .not_in(&[b"-4", b"2"]),
    );
    assert_eq!(parsed.in_ids(), b"1,3");
    assert_eq!(parsed.not_in(), b"2,4");
    let merged = AuthorVar::parse_lists(Some(b"-5"), None, AuthorLists::new().in_ids(&[b"9"]));
    assert_eq!(merged.in_ids(), b"9");
    assert_eq!(merged.not_in(), b"5");
}
