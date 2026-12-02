//! Resolve `is_embed` after singular/404 (`contracts/query/embed.md`).

use cms_query::ViewVar;

#[test]
fn empty_embed_is_not_embed() {
    let missing = ViewVar::parse(None, None, None, None, None);
    assert!(!missing.is_embed());
    assert!(!missing.is_embed_for(true, true));
    let empty = ViewVar::parse(None, Some(b""), None, None, None);
    assert!(!empty.is_embed_for(true, false));
}

#[test]
fn singular_keeps_embed() {
    let parsed = ViewVar::parse(None, Some(b"true"), None, None, None);
    assert!(parsed.is_embed());
    assert!(parsed.is_embed_for(true, false));
    assert!(parsed.is_embed_for(true, true));
}

#[test]
fn not_found_keeps_embed() {
    let parsed = ViewVar::parse(None, Some(b"0"), None, None, None);
    assert!(parsed.is_embed());
    assert!(parsed.is_embed_for(false, true));
}

#[test]
fn home_clears_embed() {
    let parsed = ViewVar::parse(None, Some(b"true"), None, None, None);
    assert!(parsed.is_embed());
    assert!(!parsed.is_embed_for(false, false));
}
