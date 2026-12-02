//! The `taxonomy`, `term` and `tax_query` clause flags after `parse_tax_query`.

/// Which taxonomy archive `taxonomy`+`term` claimed (`contracts/query/tax.md`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Tax {
    /// Missing, PHP-empty, or only one key present.
    None,
    /// Exact bytes `category`.
    Category,
    /// Exact bytes `post_tag`.
    Tag,
    /// Any other nonempty pair (`is_tax`).
    Custom,
}

/// A first-order `tax_query` node (`contracts/query/tax.md`).
///
/// Groups are present in the first-order list but do not set flags.
/// Nested children are not walked.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TaxNode<'a> {
    /// A clause with a taxonomy and optional operator.
    Clause(TaxClause<'a>),
    /// A nested group. First-order groups are skipped for flags.
    Group(&'a [TaxNode<'a>]),
}

/// A first-order `tax_query` clause (`contracts/query/tax.md`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TaxClause<'a> {
    taxonomy: &'a [u8],
    operator: Option<&'a [u8]>,
}

impl<'a> TaxClause<'a> {
    /// A clause with no operator (defaults to `IN`).
    #[must_use]
    pub const fn new(taxonomy: &'a [u8]) -> Self {
        Self {
            taxonomy,
            operator: None,
        }
    }

    /// The clause operator bytes (`IN`, `NOT IN`, `AND`, …).
    #[must_use]
    pub const fn operator(mut self, operator: &'a [u8]) -> Self {
        self.operator = Some(operator);
        self
    }
}

/// An injected taxonomy `query_var` (`contracts/query/tax.md`).
///
/// The type-object registry is not in this crate. The caller supplies the
/// taxonomy name, its `query_var` bytes, and the looked-up query value.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RegisteredTax<'a> {
    taxonomy: &'a [u8],
    query_var: &'a [u8],
    value: Option<&'a [u8]>,
    hierarchical: bool,
}

impl<'a> RegisteredTax<'a> {
    /// A registered taxonomy with no query value.
    #[must_use]
    pub const fn new(taxonomy: &'a [u8], query_var: &'a [u8]) -> Self {
        Self {
            taxonomy,
            query_var,
            value: None,
            hierarchical: false,
        }
    }

    /// The raw bytes for this taxonomy's query var.
    #[must_use]
    pub const fn value(mut self, value: &'a [u8]) -> Self {
        self.value = Some(value);
        self
    }

    /// Whether this taxonomy's rewrite is hierarchical (last path segment).
    #[must_use]
    pub const fn hierarchical(mut self, hierarchical: bool) -> Self {
        self.hierarchical = hierarchical;
        self
    }

    /// The query-var bytes after an optional hierarchical last-segment rewrite.
    ///
    /// PHP-empty original bytes are stored as-is. A nonempty hierarchical
    /// value keeps only the last path segment.
    #[must_use]
    pub fn rewritten(self) -> Box<[u8]> {
        let Some(value) = self.value else {
            return Box::default();
        };
        if php_empty(value) || !self.hierarchical {
            return Box::from(value);
        }
        crate::basename::wp_basename(value)
    }
}

const FROM_CATEGORY: u8 = 1;
const FROM_TAG: u8 = 1 << 1;
const FROM_TAX: u8 = 1 << 2;

/// The parsed taxonomy query vars (`contracts/query/tax.md`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TaxVar {
    taxonomy: Box<[u8]>,
    term: Box<[u8]>,
    kind: Tax,
    from_query: u8,
}

impl TaxVar {
    /// Parse `taxonomy` and `term` with no extra clauses.
    #[must_use]
    pub fn parse(taxonomy: Option<&[u8]>, term: Option<&[u8]>) -> Self {
        Self::parse_query(taxonomy, term, &[])
    }

    /// Parse optional raw bytes and first-order `tax_query` clauses.
    ///
    /// Missing pair bytes are empty. Both keys must be PHP-nonempty. Exact
    /// `category` / `post_tag` win on the pair; anything else is a custom
    /// taxonomy archive. A clause with operator `NOT IN` does not set a flag.
    /// A missing operator is `IN`. Clauses may set category, tag and tax
    /// together.
    #[must_use]
    pub fn parse_query(
        taxonomy: Option<&[u8]>,
        term: Option<&[u8]>,
        clauses: &[TaxClause<'_>],
    ) -> Self {
        let taxonomy = taxonomy.map(Box::from).unwrap_or_default();
        let term = term.map(Box::from).unwrap_or_default();
        let kind = if php_empty(&taxonomy) || php_empty(&term) {
            Tax::None
        } else if &*taxonomy == b"category" {
            Tax::Category
        } else if &*taxonomy == b"post_tag" {
            Tax::Tag
        } else {
            Tax::Custom
        };
        Self {
            taxonomy,
            term,
            kind,
            from_query: clause_flags(clauses),
        }
    }

    /// Parse pair bytes and a first-order mix of clauses and groups.
    ///
    /// First-order clauses set flags the same way as [`Self::parse_query`].
    /// First-order groups are skipped; nested children are not applied.
    #[must_use]
    pub fn parse_nodes(
        taxonomy: Option<&[u8]>,
        term: Option<&[u8]>,
        nodes: &[TaxNode<'_>],
    ) -> Self {
        let mut parsed = Self::parse(taxonomy, term);
        parsed.from_query = node_flags(nodes);
        parsed
    }

    /// Parse pair bytes, first-order clauses, and injected registered query vars.
    ///
    /// A registered row whose taxonomy is exact `post_tag` is skipped. PHP-empty
    /// `query_var` or value bytes do not set a flag. A nonempty value is treated
    /// as an `IN` clause for that taxonomy name. Term explode and slug
    /// sanitizing are not bound.
    #[must_use]
    pub fn parse_registered(
        taxonomy: Option<&[u8]>,
        term: Option<&[u8]>,
        clauses: &[TaxClause<'_>],
        registered: &[RegisteredTax<'_>],
    ) -> Self {
        let mut parsed = Self::parse_query(taxonomy, term, clauses);
        parsed.from_query |= registered_flags(registered);
        parsed
    }

    /// The stored `taxonomy` bytes.
    #[must_use]
    pub fn taxonomy(&self) -> &[u8] {
        &self.taxonomy
    }

    /// The stored `term` bytes.
    #[must_use]
    pub fn term(&self) -> &[u8] {
        &self.term
    }

    /// The winning taxonomy kind from `taxonomy`+`term` (not `tax_query`).
    #[must_use]
    pub const fn kind(&self) -> Tax {
        self.kind
    }

    /// Whether this is a category archive.
    #[must_use]
    pub const fn is_category(&self) -> bool {
        matches!(self.kind, Tax::Category) || self.from_query & FROM_CATEGORY != 0
    }

    /// Whether this is a tag archive.
    #[must_use]
    pub const fn is_tag(&self) -> bool {
        matches!(self.kind, Tax::Tag) || self.from_query & FROM_TAG != 0
    }

    /// Whether this is a custom-taxonomy archive (`is_tax`).
    #[must_use]
    pub const fn is_tax(&self) -> bool {
        matches!(self.kind, Tax::Custom) || self.from_query & FROM_TAX != 0
    }
}

fn clause_flags(clauses: &[TaxClause<'_>]) -> u8 {
    let mut flags = 0;
    for clause in clauses {
        if !sets_flag(clause.operator) {
            continue;
        }
        flags |= taxonomy_flag(clause.taxonomy);
    }
    flags
}

fn node_flags(nodes: &[TaxNode<'_>]) -> u8 {
    let mut flags = 0;
    for node in nodes {
        match node {
            TaxNode::Clause(clause) => {
                if sets_flag(clause.operator) {
                    flags |= taxonomy_flag(clause.taxonomy);
                }
            }
            TaxNode::Group(_) => {}
        }
    }
    flags
}

fn registered_flags(registered: &[RegisteredTax<'_>]) -> u8 {
    let mut flags = 0;
    for item in registered {
        if item.taxonomy == b"post_tag" {
            continue;
        }
        if php_empty(item.query_var) {
            continue;
        }
        let Some(value) = item.value else {
            continue;
        };
        if php_empty(value) {
            continue;
        }
        flags |= taxonomy_flag(item.taxonomy);
    }
    flags
}

fn taxonomy_flag(taxonomy: &[u8]) -> u8 {
    match taxonomy {
        b"category" => FROM_CATEGORY,
        b"post_tag" => FROM_TAG,
        _ => FROM_TAX,
    }
}

fn sets_flag(operator: Option<&[u8]>) -> bool {
    operator != Some(&b"NOT IN"[..])
}

fn php_empty(bytes: &[u8]) -> bool {
    bytes.is_empty() || bytes == b"0"
}

#[cfg(test)]
mod tests {
    use super::{RegisteredTax, Tax, TaxClause, TaxNode, TaxVar};

    #[test]
    fn missing_empty_and_one_key() {
        let missing = TaxVar::parse(None, None);
        assert_eq!(missing.taxonomy(), b"");
        assert_eq!(missing.term(), b"");
        assert_eq!(missing.kind(), Tax::None);
        assert!(!missing.is_tax());
        assert!(!TaxVar::parse(Some(b"0"), Some(b"jazz")).is_tax());
        assert!(!TaxVar::parse(Some(b"genre"), Some(b"0")).is_tax());
        assert!(!TaxVar::parse(Some(b"genre"), None).is_tax());
        assert!(!TaxVar::parse(None, Some(b"jazz")).is_tax());
    }

    #[test]
    fn custom_category_and_tag() {
        let custom = TaxVar::parse(Some(b"genre"), Some(b"jazz"));
        assert_eq!(custom.taxonomy(), b"genre");
        assert_eq!(custom.term(), b"jazz");
        assert!(custom.is_tax());
        assert!(!custom.is_category());
        assert!(!custom.is_tag());
        assert!(TaxVar::parse(Some(b"00"), Some(b"jazz")).is_tax());
        assert!(TaxVar::parse(Some(b"Category"), Some(b"news")).is_tax());
        let category = TaxVar::parse(Some(b"category"), Some(b"news"));
        assert!(category.is_category());
        assert!(!category.is_tax());
        let tag = TaxVar::parse(Some(b"post_tag"), Some(b"news"));
        assert!(tag.is_tag());
        assert!(!tag.is_tax());
    }

    #[test]
    fn clauses() {
        let category = TaxVar::parse_query(None, None, &[TaxClause::new(b"category")]);
        assert!(category.is_category());
        assert!(!category.is_tax());
        let not_in = TaxVar::parse_query(
            None,
            None,
            &[TaxClause::new(b"category").operator(b"NOT IN")],
        );
        assert!(!not_in.is_category());
        let and_tag =
            TaxVar::parse_query(None, None, &[TaxClause::new(b"post_tag").operator(b"AND")]);
        assert!(and_tag.is_tag());
        let custom = TaxVar::parse_query(None, None, &[TaxClause::new(b"genre")]);
        assert!(custom.is_tax());
        let both = TaxVar::parse_query(
            None,
            None,
            &[TaxClause::new(b"category"), TaxClause::new(b"post_tag")],
        );
        assert!(both.is_category());
        assert!(both.is_tag());
        assert!(!both.is_tax());
        let empty_tax = TaxVar::parse_query(None, None, &[TaxClause::new(b"")]);
        assert!(empty_tax.is_tax());
        let not_in_spelling =
            TaxVar::parse_query(None, None, &[TaxClause::new(b"genre").operator(b"not in")]);
        assert!(not_in_spelling.is_tax());
    }

    #[test]
    fn nested_groups_are_skipped() {
        let inner = [TaxNode::Clause(TaxClause::new(b"post_tag"))];
        let skipped = TaxVar::parse_nodes(None, None, &[TaxNode::Group(&inner)]);
        assert!(!skipped.is_tag());
        assert!(!skipped.is_tax());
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
        let first_order =
            TaxVar::parse_nodes(None, None, &[TaxNode::Clause(TaxClause::new(b"genre"))]);
        assert!(first_order.is_tax());
    }

    #[test]
    fn registered_query_vars() {
        let genre = TaxVar::parse_registered(
            None,
            None,
            &[],
            &[RegisteredTax::new(b"genre", b"genre").value(b"jazz")],
        );
        assert!(genre.is_tax());
        assert!(!genre.is_category());
        let category = TaxVar::parse_registered(
            None,
            None,
            &[],
            &[RegisteredTax::new(b"category", b"category_name").value(b"news")],
        );
        assert!(category.is_category());
        assert!(!category.is_tax());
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
                &[RegisteredTax::new(b"genre", b"0").value(b"jazz")],
            )
            .is_tax()
        );
        assert!(
            !TaxVar::parse_registered(None, None, &[], &[RegisteredTax::new(b"genre", b"genre")])
                .is_tax()
        );
        let both = TaxVar::parse_registered(
            None,
            None,
            &[TaxClause::new(b"category")],
            &[RegisteredTax::new(b"genre", b"genre").value(b"jazz")],
        );
        assert!(both.is_category());
        assert!(both.is_tax());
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
}
