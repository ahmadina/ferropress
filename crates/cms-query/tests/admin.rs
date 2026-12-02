//! Injected admin request (`contracts/query/admin.md`).

use cms_query::{
    Admin, Archive, AuthorVar, CategoryVar, DateFlags, DateParts, Home, ProbeVar, SearchVar,
    Singular, TagVar, TaxVar, TypeArchive, ViewVar,
};

fn empty_home(admin: Admin) -> Home {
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
        admin,
        cms_query::RestMain::none(),
    )
}

#[test]
fn injected_false_is_not_admin() {
    assert!(!Admin::none().is_admin());
    assert!(!Admin::from_request(false).is_admin());
}

#[test]
fn injected_true_is_admin() {
    assert!(Admin::from_request(true).is_admin());
}

#[test]
fn admin_blocks_home() {
    assert!(empty_home(Admin::none()).is_home());
    assert!(!empty_home(Admin::from_request(true)).is_home());
}
