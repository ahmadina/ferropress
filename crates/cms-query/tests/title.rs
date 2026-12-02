//! Parse `title` (`contracts/query/title.md`).

use cms_query::TitleVar;

#[test]
fn missing_empty_and_whitespace() {
    let missing = TitleVar::parse(None);
    assert_eq!(missing.as_bytes(), b"");
    assert_eq!(TitleVar::parse(Some(b"")).as_bytes(), b"");
    assert_eq!(TitleVar::parse(Some(b" \t\n\r\x0b\0")).as_bytes(), b"");
}

#[test]
fn trimmed_and_zero() {
    let parsed = TitleVar::parse(Some(b" Hello "));
    assert_eq!(parsed.as_bytes(), b"Hello");
    assert_eq!(TitleVar::parse(Some(b"0")).as_bytes(), b"0");
    assert_eq!(TitleVar::parse(Some(b"a b")).as_bytes(), b"a b");
    assert_eq!(TitleVar::parse(Some(b"x")).as_ref(), b"x");
}
