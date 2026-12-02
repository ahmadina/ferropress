//! The `taxonomy` and `term` query vars after `parse_tax_query`.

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

/// The parsed taxonomy query vars (`contracts/query/tax.md`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TaxVar {
    taxonomy: Box<[u8]>,
    term: Box<[u8]>,
    kind: Tax,
}

impl TaxVar {
    /// Parse optional raw bytes the way `parse_tax_query` reads the two keys.
    ///
    /// Missing bytes are empty. A scalar is stored as-is. Both keys must be
    /// PHP-nonempty. Exact `category` / `post_tag` win; anything else is a
    /// custom taxonomy archive.
    #[must_use]
    pub fn parse(taxonomy: Option<&[u8]>, term: Option<&[u8]>) -> Self {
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

    /// The winning taxonomy kind.
    #[must_use]
    pub const fn kind(&self) -> Tax {
        self.kind
    }

    /// Whether this is a category archive from `taxonomy`=`category`.
    #[must_use]
    pub const fn is_category(&self) -> bool {
        matches!(self.kind, Tax::Category)
    }

    /// Whether this is a tag archive from `taxonomy`=`post_tag`.
    #[must_use]
    pub const fn is_tag(&self) -> bool {
        matches!(self.kind, Tax::Tag)
    }

    /// Whether this is a custom-taxonomy archive (`is_tax`).
    #[must_use]
    pub const fn is_tax(&self) -> bool {
        matches!(self.kind, Tax::Custom)
    }
}

fn php_empty(bytes: &[u8]) -> bool {
    bytes.is_empty() || bytes == b"0"
}

#[cfg(test)]
mod tests {
    use super::{Tax, TaxVar};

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
}
