//! Parse `taxonomy`, `term` and `tax_query` clauses (`contracts/query/tax.md`).

use cms_query::{RegisteredTax, Tax, TaxClause, TaxNode, TaxVar};

#[test]
fn missing_empty_and_zero_are_not_tax() {
    let missing = TaxVar::parse(None, None);
    assert_eq!(missing.taxonomy(), b"");
    assert_eq!(missing.term(), b"");
    assert_eq!(missing.kind(), Tax::None);
    assert!(!missing.is_tax());
    assert!(!TaxVar::parse(Some(b""), Some(b"jazz")).is_tax());
    assert!(!TaxVar::parse(Some(b"genre"), Some(b"")).is_tax());
    assert!(!TaxVar::parse(Some(b"0"), Some(b"jazz")).is_tax());
    assert!(!TaxVar::parse(Some(b"genre"), Some(b"0")).is_tax());
}

#[test]
fn one_key_is_not_tax() {
    assert!(!TaxVar::parse(Some(b"genre"), None).is_tax());
    assert!(!TaxVar::parse(None, Some(b"jazz")).is_tax());
}

#[test]
fn custom_pair_is_tax() {
    let parsed = TaxVar::parse(Some(b"genre"), Some(b"jazz"));
    assert_eq!(parsed.taxonomy(), b"genre");
    assert_eq!(parsed.term(), b"jazz");
    assert!(parsed.is_tax());
    assert!(!parsed.is_category());
    assert!(!parsed.is_tag());
    assert!(TaxVar::parse(Some(b"00"), Some(b"jazz")).is_tax());
    assert!(TaxVar::parse(Some(b"Category"), Some(b"news")).is_tax());
    assert!(TaxVar::parse(Some(b"genre"), Some(b" ")).is_tax());
}

#[test]
fn category_and_tag_are_not_tax() {
    let category = TaxVar::parse(Some(b"category"), Some(b"news"));
    assert!(category.is_category());
    assert!(!category.is_tax());
    assert!(!category.is_tag());
    let tag = TaxVar::parse(Some(b"post_tag"), Some(b"news"));
    assert!(tag.is_tag());
    assert!(!tag.is_tax());
    assert!(!tag.is_category());
}

#[test]
fn in_and_and_clauses_set_flags() {
    let category = TaxVar::parse_query(None, None, &[TaxClause::new(b"category")]);
    assert!(category.is_category());
    assert!(!category.is_tax());
    let tag = TaxVar::parse_query(None, None, &[TaxClause::new(b"post_tag").operator(b"AND")]);
    assert!(tag.is_tag());
    let custom = TaxVar::parse_query(None, None, &[TaxClause::new(b"genre")]);
    assert!(custom.is_tax());
    assert!(TaxVar::parse_query(None, None, &[TaxClause::new(b"")]).is_tax());
}

#[test]
fn not_in_clause_is_not_a_flag() {
    let parsed = TaxVar::parse_query(
        None,
        None,
        &[TaxClause::new(b"category").operator(b"NOT IN")],
    );
    assert!(!parsed.is_category());
    assert!(!parsed.is_tax());
    assert!(
        TaxVar::parse_query(None, None, &[TaxClause::new(b"genre").operator(b"not in")],).is_tax()
    );
}

#[test]
fn clauses_combine() {
    let parsed = TaxVar::parse_query(
        None,
        None,
        &[TaxClause::new(b"category"), TaxClause::new(b"post_tag")],
    );
    assert!(parsed.is_category());
    assert!(parsed.is_tag());
    assert!(!parsed.is_tax());
}

#[test]
fn registered_query_var_is_tax() {
    let parsed = TaxVar::parse_registered(
        None,
        None,
        &[],
        &[RegisteredTax::new(b"genre", b"genre").value(b"jazz")],
    );
    assert!(parsed.is_tax());
    assert!(!parsed.is_category());
    assert!(!parsed.is_tag());
    let with_clause = TaxVar::parse_registered(
        None,
        None,
        &[TaxClause::new(b"category")],
        &[RegisteredTax::new(b"genre", b"genre").value(b"jazz")],
    );
    assert!(with_clause.is_category());
    assert!(with_clause.is_tax());
}

#[test]
fn registered_category_is_category() {
    let parsed = TaxVar::parse_registered(
        None,
        None,
        &[],
        &[RegisteredTax::new(b"category", b"category_name").value(b"news")],
    );
    assert!(parsed.is_category());
    assert!(!parsed.is_tax());
}

#[test]
fn registered_post_tag_and_empty_are_skipped() {
    assert!(
        !TaxVar::parse_registered(
            None,
            None,
            &[],
            &[RegisteredTax::new(b"post_tag", b"tag").value(b"news")],
        )
        .is_tag()
    );
    assert!(
        !TaxVar::parse_registered(
            None,
            None,
            &[],
            &[RegisteredTax::new(b"genre", b"genre").value(b"0")],
        )
        .is_tax()
    );
    assert!(
        !TaxVar::parse_registered(
            None,
            None,
            &[],
            &[RegisteredTax::new(b"genre", b"").value(b"jazz")],
        )
        .is_tax()
    );
    assert!(
        !TaxVar::parse_registered(None, None, &[], &[RegisteredTax::new(b"genre", b"genre")])
            .is_tax()
    );
}

#[test]
fn hierarchical_registered_uses_last_segment() {
    let path = RegisteredTax::new(b"genre", b"genre")
        .value(b"jazz/bebop")
        .hierarchical(true);
    assert_eq!(&*path.rewritten(), b"bebop");
    assert!(TaxVar::parse_registered(None, None, &[], &[path]).is_tax());
    let zero_leaf = RegisteredTax::new(b"genre", b"genre")
        .value(b"jazz/0")
        .hierarchical(true);
    assert_eq!(&*zero_leaf.rewritten(), b"0");
    assert!(TaxVar::parse_registered(None, None, &[], &[zero_leaf]).is_tax());
    let flat = RegisteredTax::new(b"genre", b"genre").value(b"jazz/bebop");
    assert_eq!(&*flat.rewritten(), b"jazz/bebop");
}

#[test]
fn nested_groups_do_not_set_flags() {
    let inner = [TaxNode::Clause(TaxClause::new(b"post_tag"))];
    let skipped = TaxVar::parse_nodes(None, None, &[TaxNode::Group(&inner)]);
    assert!(!skipped.is_tag());
    let mixed = TaxVar::parse_nodes(
        None,
        None,
        &[
            TaxNode::Clause(TaxClause::new(b"category")),
            TaxNode::Group(&inner),
        ],
    );
    assert!(mixed.is_category());
    assert!(!mixed.is_tag());
}
