//! Front page and posts page (`contracts/query/front.md`).

use cms_query::{
    Archive, AuthorVar, CategoryVar, DateFlags, DateParts, Front, FrontOptions, FrontPages, Home,
    PageVar, ProbeVar, SearchVar, Singular, TagVar, TaxVar, TypeArchive, ViewVar,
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
        cms_query::Admin::none(),
        cms_query::RestMain::none(),
    )
}

fn empty_home() -> Home {
    home(Singular::None)
}

#[test]
fn posts_home_is_front_page() {
    let parsed = Front::resolve(
        empty_home(),
        PageVar::parse(None),
        FrontOptions::new().show_on_front(b"posts"),
        &[],
        FrontPages::new(),
    );
    assert!(parsed.is_home());
    assert!(parsed.is_front_page());
    assert!(!parsed.is_page());
    assert!(!parsed.is_posts_page());
}

#[test]
fn static_front_page_from_empty_keys() {
    let parsed = Front::resolve(
        empty_home(),
        PageVar::parse(None),
        FrontOptions::new()
            .show_on_front(b"page")
            .page_on_front(b"4"),
        &[],
        FrontPages::new(),
    );
    assert!(parsed.is_page());
    assert!(!parsed.is_home());
    assert!(parsed.is_front_page());
    assert_eq!(parsed.page_id(), 4);
    let allowed = Front::resolve(
        empty_home(),
        PageVar::parse(None),
        FrontOptions::new()
            .show_on_front(b"page")
            .page_on_front(b"4"),
        &[b"preview", b"page", b"paged", b"cpage"],
        FrontPages::new(),
    );
    assert!(allowed.is_front_page());
    assert!(
        Front::resolve(
            empty_home(),
            PageVar::parse(None),
            FrontOptions::new()
                .show_on_front(b"page")
                .page_on_front(b"0"),
            &[],
            FrontPages::new(),
        )
        .is_page()
    );
}

#[test]
fn extra_keys_keep_home() {
    let parsed = Front::resolve(
        empty_home(),
        PageVar::parse(None),
        FrontOptions::new()
            .show_on_front(b"page")
            .page_on_front(b"4"),
        &[b"s"],
        FrontPages::new(),
    );
    assert!(parsed.is_home());
    assert!(!parsed.is_page());
    assert!(!parsed.is_front_page());
}

#[test]
fn page_id_posts_page() {
    let parsed = Front::resolve(
        home(Singular::Page),
        PageVar::parse(Some(b"7")),
        FrontOptions::new()
            .show_on_front(b"page")
            .page_on_front(b"4")
            .page_for_posts(b"7"),
        &[b"page_id"],
        FrontPages::new(),
    );
    assert!(parsed.is_posts_page());
    assert!(parsed.is_home());
    assert!(!parsed.is_page());
    assert!(!parsed.is_front_page());
    assert_eq!(parsed.page_id(), 7);
}

#[test]
fn static_front_copies_paged_onto_page() {
    let copied = Front::resolve(
        empty_home(),
        PageVar::parse(None),
        FrontOptions::new()
            .show_on_front(b"page")
            .page_on_front(b"4"),
        &[b"paged"],
        FrontPages::new().page(5).paged(2),
    );
    assert_eq!(copied.page(), 2);
    assert_eq!(copied.paged(), 0);
    assert!(copied.is_front_page());
    let first = Front::resolve(
        empty_home(),
        PageVar::parse(None),
        FrontOptions::new()
            .show_on_front(b"page")
            .page_on_front(b"4"),
        &[b"paged"],
        FrontPages::new().paged(1),
    );
    assert_eq!(first.page(), 1);
    assert_eq!(first.paged(), 0);
    let untouched = Front::resolve(
        empty_home(),
        PageVar::parse(None),
        FrontOptions::new()
            .show_on_front(b"page")
            .page_on_front(b"4"),
        &[b"s"],
        FrontPages::new().page(5).paged(2),
    );
    assert_eq!(untouched.page(), 5);
    assert_eq!(untouched.paged(), 2);
    let zero = Front::resolve(
        empty_home(),
        PageVar::parse(None),
        FrontOptions::new()
            .show_on_front(b"page")
            .page_on_front(b"4"),
        &[],
        FrontPages::new().page(5),
    );
    assert_eq!(zero.page(), 5);
    assert_eq!(zero.paged(), 0);
}
