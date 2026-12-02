//! Feed `posts_per_rss` and `comments_per_page` (`contracts/query/feed-limit.md`).

use cms_query::PageLimit;

fn home() -> PageLimit {
    PageLimit::resolve(None, None, None, None, b"10", false)
}

#[test]
fn feed_uses_rss_then_forces_paging() {
    let all = PageLimit::resolve(Some(b"-1"), None, None, None, b"10", false);
    assert!(all.is_nopaging());
    let feed = all.for_feed(Some(b"5"), b"7");
    assert_eq!(feed.per_page(), 5);
    assert!(!feed.is_nopaging());
    assert_eq!(home().for_feed(Some(b"-4"), b"7").per_page(), 4);
    assert_eq!(home().for_feed(Some(b"0"), b"7").per_page(), 7);
}

#[test]
fn empty_rss_uses_the_option() {
    let feed = home().for_feed(None, b"7");
    assert_eq!(feed.per_page(), 7);
    assert!(!feed.is_nopaging());
    assert_eq!(home().for_feed(Some(b""), b"7").per_page(), 7);
    assert_eq!(home().for_feed(None, b"").per_page(), 1);
}

#[test]
fn comments_per_page_uses_option_when_zero() {
    assert_eq!(home().with_comments(None, b"50").comments_per_page(), 50);
    assert_eq!(
        home().with_comments(Some(b"0"), b"50").comments_per_page(),
        50
    );
    assert_eq!(
        home().with_comments(Some(b""), b"50").comments_per_page(),
        50
    );
    assert_eq!(
        home().with_comments(Some(b"12"), b"50").comments_per_page(),
        12
    );
}
