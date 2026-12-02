//! Non-scalar already-bound query keys (`contracts/query/non-scalar.md`).

use cms_query::{
    AttachmentInput, AttachmentVar, AuthorVar, DateParts, MenuVar, NameVar, PageNameVar, PageVar,
    PostVar, SearchVar, StampVar, TimeParts, TitleVar, ViewVar, WeekVar,
};

#[test]
fn p_is_zero_and_not_found() {
    let parsed = PostVar::parse_non_scalar();
    assert_eq!(parsed.value(), 0);
    assert!(!parsed.is_single());
    assert!(parsed.is_not_found());
}

#[test]
fn absint_keys_store_zero() {
    assert_eq!(PageVar::parse_non_scalar().value(), 0);
    assert!(!PageVar::parse_non_scalar().is_page());
    let parts = DateParts::parse_non_scalar();
    assert_eq!(parts.year(), 0);
    assert_eq!(parts.monthnum(), 0);
    assert_eq!(parts.day(), 0);
    assert_eq!(WeekVar::parse_non_scalar().value(), 0);
    assert_eq!(
        ViewVar::parse_non_scalar_paged(None, None, None, None).paged(),
        0
    );
}

#[test]
fn string_keys_store_empty() {
    assert_eq!(StampVar::parse_non_scalar().as_bytes(), b"");
    assert!(!StampVar::parse_non_scalar().is_set());
    let clock = TimeParts::parse_non_scalar();
    assert_eq!(clock.hour(), None);
    assert_eq!(clock.minute(), None);
    assert_eq!(clock.second(), None);
    assert_eq!(MenuVar::parse_non_scalar().as_bytes(), b"");
    assert_eq!(MenuVar::parse_non_scalar().value(), None);
    assert_eq!(NameVar::parse_non_scalar().as_bytes(), b"");
    assert!(!NameVar::parse_non_scalar().is_single());
    assert_eq!(PageNameVar::parse_non_scalar().as_bytes(), b"");
    assert!(!PageNameVar::parse_non_scalar().is_page());
    assert_eq!(TitleVar::parse_non_scalar().as_bytes(), b"");
    let author = AuthorVar::parse_non_scalar(Some(b"alice"));
    assert_eq!(author.as_bytes(), b"");
    assert_eq!(author.name(), b"alice");
    assert!(author.is_author());
    assert!(!AuthorVar::parse_non_scalar(None).is_author());
}

#[test]
fn search_is_present_and_empty() {
    let parsed = SearchVar::parse_non_scalar();
    assert_eq!(parsed.as_bytes(), b"");
    assert!(parsed.is_search());
}

#[test]
fn attachment_skips_remap_and_zeros_id() {
    let parsed = AttachmentVar::parse_non_scalar(
        AttachmentInput::new()
            .attachment(b"keep")
            .subpost(b"new")
            .attachment_id(b"9")
            .subpost_id(b"4"),
    );
    assert_eq!(parsed.as_bytes(), b"keep");
    assert_eq!(parsed.id(), 0);
    assert!(parsed.is_attachment());
}
