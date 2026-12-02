//! Injected REST main query (`contracts/query/rest.md`).

use cms_query::{
    Admin, Archive, AuthorVar, CategoryVar, DateFlags, DateParts, Home, ProbeVar, RestMain,
    SearchVar, Singular, TagVar, TaxVar, TypeArchive, ViewVar,
};

fn empty_home(rest: RestMain) -> Home {
    Home::resolve(
        Singular::None,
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
        rest,
    )
}

#[test]
fn serving_alone_does_not_block_home() {
    assert!(empty_home(RestMain::from_request(true, false)).is_home());
}

#[test]
fn main_alone_does_not_block_home() {
    assert!(empty_home(RestMain::from_request(false, true)).is_home());
}

#[test]
fn serving_main_blocks_home() {
    assert!(empty_home(RestMain::none()).is_home());
    assert!(!empty_home(RestMain::from_request(true, true)).is_home());
}
