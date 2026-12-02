//! Parse `no_found_rows` (`contracts/query/found-rows.md`).

use cms_query::FoundRows;

#[test]
fn missing_and_zero_count_rows() {
    assert!(!FoundRows::parse(None).is_skipped());
    assert!(!FoundRows::parse(Some(b"")).is_skipped());
    assert!(!FoundRows::parse(Some(b"0")).is_skipped());
}

#[test]
fn truthy_skips_the_count() {
    assert!(FoundRows::parse(Some(b"1")).is_skipped());
    assert!(FoundRows::parse(Some(b"true")).is_skipped());
    assert!(FoundRows::parse(Some(b"false")).is_skipped());
}
