//! Resolve `is_archive` (`contracts/query/archive.md`).

use cms_query::{
    Archive, AuthorVar, CategoryVar, DateFlags, DateParts, TagVar, TaxVar, TypeArchive, TypeVar,
};

fn resolve(
    year: Option<&[u8]>,
    author: Option<&[u8]>,
    cat: Option<&[u8]>,
    tag: Option<&[u8]>,
    tag_id: Option<&[u8]>,
    taxonomy: Option<&[u8]>,
    term: Option<&[u8]>,
) -> Archive {
    Archive::resolve(
        DateFlags::resolve(DateParts::parse(year, None, None)),
        &AuthorVar::parse(author, None),
        &CategoryVar::parse(cat, None),
        &TagVar::parse(tag, tag_id),
        &TaxVar::parse(taxonomy, term),
        TypeArchive::none(),
    )
}

#[test]
fn unset_flags_are_not_archive() {
    assert!(!resolve(None, None, None, None, None, None, None).is_archive());
    assert!(
        !resolve(
            None,
            Some(b"0"),
            Some(b"-1"),
            None,
            Some(b"0"),
            Some(b"genre"),
            Some(b"0")
        )
        .is_archive()
    );
}

#[test]
fn date_is_archive() {
    assert!(resolve(Some(b"2026"), None, None, None, None, None, None).is_archive());
}

#[test]
fn author_is_archive() {
    assert!(resolve(None, Some(b"1"), None, None, None, None, None).is_archive());
}

#[test]
fn category_is_archive() {
    assert!(resolve(None, None, Some(b"1,-2"), None, None, None, None).is_archive());
}

#[test]
fn tag_is_archive() {
    assert!(resolve(None, None, None, Some(b"0"), None, None, None).is_archive());
    assert!(resolve(None, None, None, None, Some(b"4"), None, None).is_archive());
}

#[test]
fn tax_is_archive() {
    assert!(resolve(None, None, None, None, None, Some(b"genre"), Some(b"jazz")).is_archive());
    assert!(
        resolve(
            None,
            None,
            None,
            None,
            None,
            Some(b"category"),
            Some(b"news")
        )
        .is_archive()
    );
    assert!(
        resolve(
            None,
            None,
            None,
            None,
            None,
            Some(b"post_tag"),
            Some(b"news")
        )
        .is_archive()
    );
}

#[test]
fn type_archive_is_archive() {
    assert!(
        Archive::resolve(
            DateFlags::resolve(DateParts::parse(None, None, None)),
            &AuthorVar::parse(None, None),
            &CategoryVar::parse(None, None),
            &TagVar::parse(None, None),
            &TaxVar::parse(None, None),
            TypeArchive::resolve(&TypeVar::parse(Some(b"book")), Some(b"1")),
        )
        .is_archive()
    );
    assert!(
        !Archive::resolve(
            DateFlags::resolve(DateParts::parse(None, None, None)),
            &AuthorVar::parse(None, None),
            &CategoryVar::parse(None, None),
            &TagVar::parse(None, None),
            &TaxVar::parse(None, None),
            TypeArchive::resolve(&TypeVar::parse_list(&[b"book"]), Some(b"1")),
        )
        .is_archive()
    );
}
