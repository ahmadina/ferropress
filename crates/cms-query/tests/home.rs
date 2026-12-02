//! Resolve `is_home` (`contracts/query/home.md`).

use cms_query::{
    Archive, AuthorVar, CategoryVar, DateFlags, DateParts, Home, ProbeVar, SearchVar, Singular,
    TagVar, TaxVar, ViewVar,
};

#[derive(Clone, Copy)]
struct Keys<'a> {
    singular: Singular,
    archive: Archive,
    search: Option<&'a [u8]>,
    feed: Option<&'a [u8]>,
    trackback: Option<&'a [u8]>,
    robots: Option<&'a [u8]>,
    favicon: Option<&'a [u8]>,
    sitemap: Option<&'a [u8]>,
}

impl Default for Keys<'_> {
    fn default() -> Self {
        Self {
            singular: Singular::None,
            archive: empty_archive(),
            search: None,
            feed: None,
            trackback: None,
            robots: None,
            favicon: None,
            sitemap: None,
        }
    }
}

fn empty_archive() -> Archive {
    Archive::resolve(
        DateFlags::resolve(DateParts::parse(None, None, None)),
        &AuthorVar::parse(None, None),
        &CategoryVar::parse(None, None),
        &TagVar::parse(None, None),
        &TaxVar::parse(None, None),
        cms_query::TypeArchive::none(),
    )
}

fn resolve(keys: Keys<'_>) -> Home {
    Home::resolve(
        keys.singular,
        keys.archive,
        &SearchVar::parse(keys.search),
        &ViewVar::parse(keys.feed, None, keys.trackback, None, None),
        &ProbeVar::parse(keys.robots, keys.favicon, keys.sitemap),
        cms_query::Admin::none(),
        cms_query::RestMain::none(),
    )
}

#[test]
fn empty_query_is_home() {
    assert!(resolve(Keys::default()).is_home());
}

#[test]
fn singular_is_not_home() {
    assert!(
        !resolve(Keys {
            singular: Singular::Single,
            ..Keys::default()
        })
        .is_home()
    );
    assert!(
        !resolve(Keys {
            singular: Singular::Page,
            ..Keys::default()
        })
        .is_home()
    );
}

#[test]
fn archive_search_and_feed_are_not_home() {
    let date = Archive::resolve(
        DateFlags::resolve(DateParts::parse(Some(b"2026"), None, None)),
        &AuthorVar::parse(None, None),
        &CategoryVar::parse(None, None),
        &TagVar::parse(None, None),
        &TaxVar::parse(None, None),
        cms_query::TypeArchive::none(),
    );
    assert!(
        !resolve(Keys {
            archive: date,
            ..Keys::default()
        })
        .is_home()
    );
    assert!(
        !resolve(Keys {
            search: Some(b""),
            ..Keys::default()
        })
        .is_home()
    );
    assert!(
        !resolve(Keys {
            feed: Some(b"rss2"),
            ..Keys::default()
        })
        .is_home()
    );
}

#[test]
fn trackback_and_probes_are_not_home() {
    assert!(
        !resolve(Keys {
            trackback: Some(b"1"),
            ..Keys::default()
        })
        .is_home()
    );
    assert!(
        !resolve(Keys {
            robots: Some(b"1"),
            ..Keys::default()
        })
        .is_home()
    );
    assert!(
        !resolve(Keys {
            favicon: Some(b"1"),
            ..Keys::default()
        })
        .is_home()
    );
    assert!(
        !resolve(Keys {
            sitemap: Some(b"index"),
            ..Keys::default()
        })
        .is_home()
    );
}
