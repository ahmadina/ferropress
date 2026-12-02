//! Rewrite `comments-` feeds (`contracts/query/comment-feed.md`).

use cms_query::ViewVar;

#[test]
fn prefix_is_stripped_and_is_feed() {
    let parsed = ViewVar::parse(Some(b"comments-rss2"), None, None, None, None);
    assert_eq!(parsed.feed(), b"rss2");
    assert_eq!(parsed.withcomments(), b"1");
    assert!(parsed.is_feed());
    assert!(parsed.is_comment_feed(None, false, false));
    let only = ViewVar::parse(Some(b"comments-"), None, None, None, None);
    assert_eq!(only.feed(), b"");
    assert!(only.is_feed());
    assert!(only.is_comment_feed(None, false, false));
    let nested = ViewVar::parse(Some(b"foo-comments-rss2"), None, None, None, None);
    assert_eq!(nested.feed(), b"foo-rss2");
    assert!(nested.is_comment_feed(None, false, false));
    let case = ViewVar::parse(Some(b"COMMENTS-rss2"), None, None, None, None);
    assert_eq!(case.feed(), b"COMMENTS-rss2");
    assert!(!case.is_comment_feed(None, false, false));
}

#[test]
fn prefix_overrides_withcomments() {
    let parsed = ViewVar::parse(Some(b"comments-rss2"), None, None, None, Some(b"0"));
    assert_eq!(parsed.withcomments(), b"1");
    assert!(parsed.is_comment_feed(None, false, false));
}

#[test]
fn explicit_withcomments_is_comment_feed() {
    let parsed = ViewVar::parse(Some(b"rss2"), None, None, None, Some(b"1"));
    assert_eq!(parsed.feed(), b"rss2");
    assert_eq!(parsed.withcomments(), b"1");
    assert!(parsed.is_comment_feed(None, false, false));
    let zero = ViewVar::parse(Some(b"rss2"), None, None, None, Some(b"0"));
    assert!(!zero.is_comment_feed(None, false, false));
    let none = ViewVar::parse(Some(b"rss2"), None, None, None, None);
    assert!(!none.is_comment_feed(None, false, false));
}

#[test]
fn singular_feed_defaults_to_comment_feed() {
    let parsed = ViewVar::parse(Some(b"rss2"), None, None, None, None);
    assert!(parsed.is_comment_feed(None, true, false));
    assert!(parsed.is_comment_feed(Some(b""), true, false));
    assert!(parsed.is_comment_feed(Some(b"0"), true, false));
    assert!(!parsed.is_comment_feed(None, false, false));
}

#[test]
fn withoutcomments_blocks_singular_default() {
    let parsed = ViewVar::parse(Some(b"rss2"), None, None, None, None);
    assert!(!parsed.is_comment_feed(Some(b"1"), true, false));
    let forced = ViewVar::parse(Some(b"rss2"), None, None, None, Some(b"1"));
    assert!(forced.is_comment_feed(Some(b"1"), true, false));
}

#[test]
fn posts_page_clears_comment_feed_unless_withcomments() {
    let feed = ViewVar::parse(Some(b"rss2"), None, None, None, None);
    assert!(!feed.is_comment_feed(None, true, true));
    assert!(!feed.is_comment_feed(None, false, true));
    let explicit = ViewVar::parse(Some(b"rss2"), None, None, None, Some(b"1"));
    assert!(explicit.is_comment_feed(None, false, true));
    let zero = ViewVar::parse(Some(b"rss2"), None, None, None, Some(b"0"));
    assert!(!zero.is_comment_feed(None, true, true));
    let prefixed = ViewVar::parse(Some(b"comments-rss2"), None, None, None, None);
    assert!(prefixed.is_comment_feed(None, false, true));
}
