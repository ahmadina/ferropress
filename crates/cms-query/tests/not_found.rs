//! Resolve `is_404` (`contracts/query/not-found.md`).

use cms_query::{DateFlags, DateParts, ErrorVar, NotFound, NotFoundFlags, PostVar};

fn resolve(error: Option<&[u8]>, p: Option<&[u8]>, monthnum: Option<&[u8]>) -> NotFound {
    NotFound::resolve(
        &ErrorVar::parse(error),
        PostVar::parse(p),
        DateFlags::resolve(DateParts::parse(None, monthnum, None)),
    )
}

#[test]
fn missing_empty_and_zero_are_not_404() {
    assert!(!resolve(None, None, None).is_404());
    assert!(!ErrorVar::parse(None).matches_not_found());
    assert_eq!(ErrorVar::parse(None).as_bytes(), b"");
    assert!(!resolve(Some(b""), None, None).is_404());
    assert!(!resolve(Some(b"0"), None, None).is_404());
}

#[test]
fn error_404_is_not_found() {
    assert!(resolve(Some(b"404"), None, None).is_404());
    assert!(ErrorVar::parse(Some(b"404")).matches_not_found());
    assert!(resolve(Some(b"0404"), None, None).is_404());
    assert!(resolve(Some(b"404 "), None, None).is_404());
    assert!(!resolve(Some(b"404abc"), None, None).is_404());
}

#[test]
fn negative_p_is_not_found() {
    assert!(resolve(None, Some(b"-1"), None).is_404());
    assert!(!resolve(None, Some(b"1"), None).is_404());
}

#[test]
fn invalid_date_is_not_found() {
    assert!(resolve(None, None, Some(b"13")).is_404());
    assert!(!resolve(None, None, Some(b"5")).is_404());
}

#[test]
fn reset_keeps_feed_and_drops_other_flags() {
    let feed = NotFoundFlags::apply(true);
    assert!(feed.is_404());
    assert!(feed.is_feed());
    let quiet = NotFoundFlags::apply(false);
    assert!(quiet.is_404());
    assert!(!quiet.is_feed());
}
