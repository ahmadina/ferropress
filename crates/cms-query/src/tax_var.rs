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
        flags |= match clause.taxonomy {
            b"category" => FROM_CATEGORY,
            b"post_tag" => FROM_TAG,
            _ => FROM_TAX,
        };
    }
    flags
}

fn sets_flag(operator: Option<&[u8]>) -> bool {
    operator != Some(&b"NOT IN"[..])
}

fn php_empty(bytes: &[u8]) -> bool {
    bytes.is_empty() || bytes == b"0"
}

#[cfg(test)]
mod tests {
    use super::{Tax, TaxClause, TaxVar};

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
}
