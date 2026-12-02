//! Parse `menu_order` (`contracts/query/menu.md`).

use cms_query::MenuVar;

#[test]
fn missing_and_empty_stay_empty() {
    let missing = MenuVar::parse(None);
    assert_eq!(missing.value(), None);
    assert_eq!(missing.as_bytes(), b"");
    assert_eq!(MenuVar::parse(Some(b"")).value(), None);
}

#[test]
fn nonempty_is_absint() {
    assert_eq!(MenuVar::parse(Some(b"0")).value(), Some(0));
    assert_eq!(MenuVar::parse(Some(b"0")).as_bytes(), b"0");
    assert_eq!(MenuVar::parse(Some(b"4")).value(), Some(4));
    assert_eq!(MenuVar::parse(Some(b"-3")).value(), Some(3));
    assert_eq!(MenuVar::parse(Some(b" 2abc")).value(), Some(2));
    assert_eq!(MenuVar::parse(Some(b" ")).value(), Some(0));
}
