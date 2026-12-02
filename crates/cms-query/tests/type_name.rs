//! Parse `post_type` (`contracts/query/type.md`).

use cms_query::TypeVar;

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
}
