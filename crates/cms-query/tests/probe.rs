//! Parse `robots`, `favicon` and `sitemap` (`contracts/query/probe.md`).

use cms_query::{Probe, ProbeVar};

#[test]
fn missing_empty_and_zero_are_not_a_probe() {
    let missing = ProbeVar::parse(None, None, None);
    assert_eq!(missing.robots(), b"");
    assert_eq!(missing.favicon(), b"");
    assert_eq!(missing.sitemap(), b"");
    assert!(!missing.is_robots());
    assert!(!missing.is_favicon());
    assert!(!missing.is_sitemap());
    assert!(matches!(missing.probe(), Probe::None));
    let empty = ProbeVar::parse(Some(b""), Some(b"0"), Some(b""));
    assert!(!empty.is_robots());
    assert!(!empty.is_favicon());
    assert!(!empty.is_sitemap());
}

#[test]
fn robots_wins_over_later_keys() {
    let parsed = ProbeVar::parse(Some(b"1"), Some(b"1"), Some(b"1"));
    assert_eq!(parsed.robots(), b"1");
    assert!(parsed.is_robots());
    assert!(!parsed.is_favicon());
    assert!(!parsed.is_sitemap());
    assert!(matches!(parsed.probe(), Probe::Robots));
    assert!(ProbeVar::parse(Some(b"00"), Some(b"1"), None).is_robots());
}

#[test]
fn favicon_wins_over_sitemap() {
    let parsed = ProbeVar::parse(Some(b"0"), Some(b"1"), Some(b"1"));
    assert!(parsed.is_favicon());
    assert!(!parsed.is_robots());
    assert!(!parsed.is_sitemap());
    assert_eq!(parsed.favicon(), b"1");
    assert!(ProbeVar::parse(None, Some(b" "), Some(b"index")).is_favicon());
}

#[test]
fn sitemap_when_earlier_keys_are_empty() {
    let parsed = ProbeVar::parse(None, Some(b""), Some(b"index"));
    assert!(parsed.is_sitemap());
    assert!(!parsed.is_robots());
    assert!(!parsed.is_favicon());
    assert_eq!(parsed.sitemap(), b"index");
    assert!(matches!(parsed.probe(), Probe::Sitemap));
}
