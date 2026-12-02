//! Fill `posts_per_page` and `nopaging` (`contracts/query/page-limit.md`).

use cms_query::PageLimit;

#[test]
fn empty_uses_the_option() {
    let parsed = PageLimit::resolve(None, None, None, None, b"10", false);
    assert_eq!(parsed.per_page(), 10);
    assert!(!parsed.is_nopaging());
    assert_eq!(
        PageLimit::resolve(Some(b""), None, None, None, b"10", false).per_page(),
        10
    );
    assert_eq!(
        PageLimit::resolve(Some(b"0"), None, None, None, b"10", false).per_page(),
        10
    );
    assert_eq!(
        PageLimit::resolve(Some(b"5"), None, None, None, b"10", false).per_page(),
        5
    );
}

#[test]
fn showposts_overrides_when_truthy() {
    assert_eq!(
        PageLimit::resolve(Some(b"10"), Some(b"3"), None, None, b"10", false).per_page(),
        3
    );
    assert_eq!(
        PageLimit::resolve(Some(b"10"), Some(b"0"), None, None, b"10", false).per_page(),
        10
    );
    assert_eq!(
        PageLimit::resolve(Some(b"10"), Some(b"-1"), None, None, b"10", false).per_page(),
        -1
    );
    assert!(PageLimit::resolve(Some(b"10"), Some(b"-1"), None, None, b"10", false).is_nopaging());
}

#[test]
fn archive_page_overrides_on_listing() {
    assert_eq!(
        PageLimit::resolve(Some(b"10"), None, Some(b"4"), None, b"10", true).per_page(),
        4
    );
    assert_eq!(
        PageLimit::resolve(Some(b"10"), None, Some(b"4"), None, b"10", false).per_page(),
        10
    );
    assert_eq!(
        PageLimit::resolve(Some(b"10"), None, Some(b"0"), None, b"10", true).per_page(),
        10
    );
    assert_eq!(
        PageLimit::resolve(Some(b"10"), Some(b"3"), Some(b"8"), None, b"10", true).per_page(),
        8
    );
}

#[test]
fn minus_one_is_nopaging_then_clamp() {
    let all = PageLimit::resolve(Some(b"-1"), None, None, None, b"10", false);
    assert_eq!(all.per_page(), -1);
    assert!(all.is_nopaging());
    let kept = PageLimit::resolve(Some(b"10"), None, None, Some(b"1"), b"10", false);
    assert_eq!(kept.per_page(), 10);
    assert!(kept.is_nopaging());
    assert!(!PageLimit::resolve(Some(b"10"), None, None, Some(b""), b"10", false).is_nopaging());
    assert_eq!(
        PageLimit::resolve(Some(b"-5"), None, None, None, b"10", false).per_page(),
        5
    );
    assert!(!PageLimit::resolve(Some(b"-5"), None, None, None, b"10", false).is_nopaging());
    assert_eq!(
        PageLimit::resolve(Some(b"00"), None, None, None, b"10", false).per_page(),
        1
    );
}
