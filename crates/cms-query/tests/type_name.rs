//! Parse `post_type` (`contracts/query/type.md`,
//! `contracts/query/type-archive.md`).

use cms_query::{TypeArchive, TypeVar};

#[test]
fn missing_empty_and_zero() {
    assert_eq!(TypeVar::parse(None).as_bytes(), b"");
    assert_eq!(TypeVar::parse(Some(b"")).as_bytes(), b"");
    assert_eq!(TypeVar::parse(Some(b"0")).as_bytes(), b"0");
    assert_eq!(TypeVar::parse_list(&[]).as_bytes(), b"");
}

#[test]
fn scalar_is_sanitize_key() {
    assert_eq!(TypeVar::parse(Some(b"Post")).as_bytes(), b"post");
    assert_eq!(TypeVar::parse(Some(b"post,page")).as_bytes(), b"postpage");
    assert_eq!(TypeVar::parse(Some(b"foo.bar")).as_bytes(), b"foobar");
    assert_eq!(TypeVar::parse(Some(b"my_type-2")).as_bytes(), b"my_type-2");
    assert_eq!(TypeVar::parse(Some(b"00")).as_ref(), b"00");
}

#[test]
fn list_is_sanitized_unique_sorted() {
    let list = TypeVar::parse_list(&[b"Page", b"post", b"page"]);
    assert_eq!(list.as_bytes(), b"page,post");
    assert_eq!(
        TypeVar::parse_list(&[b"attachment"]).as_bytes(),
        b"attachment"
    );
    assert!(TypeVar::parse_list(&[]).is_list());
    assert!(!TypeVar::parse(Some(b"post")).is_list());
}

#[test]
fn scalar_with_archive_is_type_archive() {
    let book = TypeVar::parse(Some(b"book"));
    assert!(TypeArchive::resolve(&book, Some(b"1")).is_type_archive());
    assert!(TypeArchive::resolve(&book, Some(b"news")).is_type_archive());
}

#[test]
fn empty_zero_and_missing_are_not_type_archive() {
    let book = TypeVar::parse(Some(b"book"));
    assert!(!TypeArchive::resolve(&book, Some(b"0")).is_type_archive());
    assert!(!TypeArchive::resolve(&book, Some(b"")).is_type_archive());
    assert!(!TypeArchive::resolve(&book, None).is_type_archive());
    assert!(!TypeArchive::resolve(&TypeVar::parse(Some(b"0")), Some(b"1")).is_type_archive());
    assert!(!TypeArchive::resolve(&TypeVar::parse(None), Some(b"1")).is_type_archive());
    assert!(!TypeArchive::none().is_type_archive());
}

#[test]
fn list_is_not_type_archive() {
    assert!(!TypeArchive::resolve(&TypeVar::parse_list(&[b"book"]), Some(b"1")).is_type_archive());
    assert!(!TypeArchive::resolve(&TypeVar::parse_list(&[]), Some(b"1")).is_type_archive());
}
