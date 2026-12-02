//! Rewrite `comments-` feeds (`contracts/query/comment-feed.md`).

use cms_query::ViewVar;

#[test]
fn prefix_is_stripped_and_is_feed() {
    let parsed = ViewVar::parse(Some(b"comments-rss2"), None, None, None, None);
    assert_eq!(parsed.feed(), b"rss2");
    assert_eq!(parsed.withcomments(), b"1");
    assert!(parsed.is_feed());
    assert!(parsed.is_comment_feed(None, false));
    let only = ViewVar::parse(Some(b"comments-"), None, None, None, None);
    assert_eq!(only.feed(), b"");
    assert!(only.is_feed());
    assert!(only.is_comment_feed(None, false));
    let nested = ViewVar::parse(Some(b"foo-comments-rss2"), None, None, None, None);
    assert_eq!(nested.feed(), b"foo-rss2");
    assert!(nested.is_comment_feed(None, false));
    let case = ViewVar::parse(Some(b"COMMENTS-rss2"), None, None, None, None);
    assert_eq!(case.feed(), b"COMMENTS-rss2");
    assert!(!case.is_comment_feed(None, false));
}

#[test]
fn prefix_overrides_withcomments() {
    let parsed = ViewVar::parse(Some(b"comments-rss2"), None, None, None, Some(b"0"));
    assert_eq!(parsed.withcomments(), b"1");
    assert!(parsed.is_comment_feed(None, false));
}

#[test]
fn explicit_withcomments_is_comment_feed() {
    let parsed = ViewVar::parse(Some(b"rss2"), None, None, None, Some(b"1"));
    assert_eq!(parsed.feed(), b"rss2");
    assert_eq!(parsed.withcomments(), b"1");
    assert!(parsed.is_comment_feed(None, false));
    let zero = ViewVar::parse(Some(b"rss2"), None, None, None, Some(b"0"));
    assert!(!zero.is_comment_feed(None, false));
    let none = ViewVar::parse(Some(b"rss2"), None, None, None, None);
    assert!(!none.is_comment_feed(None, false));
}

#[test]
fn singular_feed_defaults_to_comment_feed() {
    let parsed = ViewVar::parse(Some(b"rss2"), None, None, None, None);
    assert!(parsed.is_comment_feed(None, true));
    assert!(parsed.is_comment_feed(Some(b""), true));
    assert!(parsed.is_comment_feed(Some(b"0"), true));
    assert!(!parsed.is_comment_feed(None, false));
}

#[test]
fn withoutcomments_blocks_singular_default() {
    let parsed = ViewVar::parse(Some(b"rss2"), None, None, None, None);
    assert!(!parsed.is_comment_feed(Some(b"1"), true));
    let forced = ViewVar::parse(Some(b"rss2"), None, None, None, Some(b"1"));
    assert!(forced.is_comment_feed(Some(b"1"), true));
}
