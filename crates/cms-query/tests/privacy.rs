//! Privacy-policy from `page_id` (`contracts/query/privacy.md`).

use cms_query::{
    Admin, Archive, AuthorVar, CategoryVar, DateFlags, DateParts, Front, FrontOptions, FrontPages,
    Home, PageVar, ProbeVar, RestMain, SearchVar, Singular, TagVar, TaxVar, TypeArchive, ViewVar,
};

fn home(singular: Singular) -> Home {
    Home::resolve(
        singular,
        Archive::resolve(
            DateFlags::resolve(DateParts::parse(None, None, None)),
            &AuthorVar::parse(None, None),
            &CategoryVar::parse(None, None),
            &TagVar::parse(None, None),
            &TaxVar::parse(None, None),
            TypeArchive::none(),
        ),
        &SearchVar::parse(None),
        &ViewVar::parse(None, None, None, None, None),
        &ProbeVar::parse(None, None, None),
        Admin::none(),
        RestMain::none(),
    )
}

#[test]
fn page_id_match_is_privacy() {
    let parsed = Front::resolve(
        home(Singular::Page),
        PageVar::parse(Some(b"9")),
        FrontOptions::new().privacy_policy(b"9"),
        &[b"page_id"],
        FrontPages::new(),
    );
    assert!(parsed.is_privacy_policy());
    assert_eq!(parsed.page_id(), 9);
}

#[test]
fn mismatch_and_zero_are_not_privacy() {
    assert!(
        !Front::resolve(
            home(Singular::Page),
            PageVar::parse(Some(b"9")),
            FrontOptions::new().privacy_policy(b"8"),
            &[b"page_id"],
            FrontPages::new(),
        )
        .is_privacy_policy()
    );
    assert!(
        !Front::resolve(
            home(Singular::None),
            PageVar::parse(None),
            FrontOptions::new().privacy_policy(b"9"),
            &[],
            FrontPages::new(),
        )
        .is_privacy_policy()
    );
    assert!(
        !Front::resolve(
            home(Singular::Page),
            PageVar::parse(Some(b"9")),
            FrontOptions::new(),
            &[b"page_id"],
            FrontPages::new(),
        )
        .is_privacy_policy()
    );
}

#[test]
fn static_front_privacy_uses_corrected_id() {
    let parsed = Front::resolve(
        home(Singular::None),
        PageVar::parse(None),
        FrontOptions::new()
            .show_on_front(b"page")
            .page_on_front(b"9")
            .privacy_policy(b"9"),
        &[],
        FrontPages::new(),
    );
    assert!(parsed.is_privacy_policy());
    assert!(parsed.is_page());
    assert_eq!(parsed.page_id(), 9);
}
