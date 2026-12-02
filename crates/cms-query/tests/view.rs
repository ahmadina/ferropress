//! Parse `feed`, `embed`, `tb` and `paged` (`contracts/query/view.md`).

use cms_query::ViewVar;

#[test]
fn missing_empty_are_not_a_view() {
    let missing = ViewVar::parse(None, None, None, None, None);
    assert_eq!(missing.feed(), b"");
    assert_eq!(missing.embed(), b"");
    assert_eq!(missing.trackback(), b"");
    assert_eq!(missing.paged(), 0);
    assert!(!missing.is_feed());
    assert!(!missing.is_embed());
    assert!(!missing.is_trackback());
    assert!(!missing.is_paged());
    let empty = ViewVar::parse(Some(b""), Some(b""), Some(b""), Some(b""), None);
    assert!(!empty.is_feed());
    assert!(!empty.is_embed());
    assert!(!empty.is_trackback());
    assert!(!empty.is_paged());
}

#[test]
fn zero_bytes_are_a_feed() {
    let parsed = ViewVar::parse(Some(b"0"), None, None, None, None);
    assert_eq!(parsed.feed(), b"0");
    assert!(parsed.is_feed());
    assert!(!parsed.is_embed());
    let rss = ViewVar::parse(Some(b"rss2"), None, None, None, None);
    assert_eq!(rss.feed(), b"rss2");
    assert!(rss.is_feed());
}

#[test]
fn embed_and_trackback_are_not_trimmed() {
    let embed = ViewVar::parse(None, Some(b" true "), None, None, None);
    assert_eq!(embed.embed(), b" true ");
    assert!(embed.is_embed());
    let tb = ViewVar::parse(None, None, Some(b"1"), None, None);
    assert_eq!(tb.trackback(), b"1");
    assert!(tb.is_trackback());
}

#[test]
fn paged_greater_than_one_is_paged() {
    assert!(!ViewVar::parse(None, None, None, Some(b"0"), None).is_paged());
    assert!(!ViewVar::parse(None, None, None, Some(b"1"), None).is_paged());
    let parsed = ViewVar::parse(None, None, None, Some(b"2"), None);
    assert_eq!(parsed.paged(), 2);
    assert!(parsed.is_paged());
    assert_eq!(
        ViewVar::parse(None, None, None, Some(b"-3"), None).paged(),
        3
    );
    assert!(ViewVar::parse(None, None, None, Some(b"-3"), None).is_paged());
    assert_eq!(
        ViewVar::parse(None, None, None, Some(b"2abc"), None).paged(),
        2
    );
}
