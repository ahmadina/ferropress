//! The `tag` and `tag_id` query vars after `parse_query` / `parse_tax_query`.

use php_value::PhpString;
use php_value::Value;
use php_value::ops::Collect;

/// The parsed tag query vars (`contracts/query/tag.md`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TagVar {
    slug: Box<[u8]>,
    id: Box<[u8]>,
}

impl TagVar {
    /// Parse optional raw bytes the way `parse_query` reads the two keys.
    ///
    /// `tag` is stored as-is. `tag_id` stays empty when PHP-empty, otherwise
    /// `absint`. A nonempty slug or a non-empty `tag_id` is a tag archive.
    #[must_use]
    pub fn parse(tag: Option<&[u8]>, tag_id: Option<&[u8]>) -> Self {
        let slug = tag.map(Box::from).unwrap_or_default();
        let raw_id = tag_id.unwrap_or(&[]);
        let id = if php_empty(raw_id) {
            Box::default()
        } else {
            absint(raw_id).to_string().into_bytes().into()
        };
        Self { slug, id }
    }

    /// The stored `tag` bytes (not sanitized).
    #[must_use]
    pub fn as_bytes(&self) -> &[u8] {
        &self.slug
    }

    /// The stored `tag_id` bytes after `absint`, or empty.
    #[must_use]
    pub fn id(&self) -> &[u8] {
        &self.id
    }

    /// Whether this is a tag archive (`is_tag`).
    #[must_use]
    pub fn is_tag(&self) -> bool {
        !self.slug.is_empty() || !self.id.is_empty()
    }
}

fn php_empty(bytes: &[u8]) -> bool {
    bytes.is_empty() || bytes == b"0"
}

fn absint(bytes: &[u8]) -> i64 {
    php_int(bytes).saturating_abs()
}

fn php_int(bytes: &[u8]) -> i64 {
    let value = Value::from(PhpString::from(bytes));
    let mut cx = Collect::default();
    value.to_int(&mut cx).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::TagVar;

    #[test]
    fn missing_empty_and_zero_id() {
        let missing = TagVar::parse(None, None);
        assert_eq!(missing.as_bytes(), b"");
        assert_eq!(missing.id(), b"");
        assert!(!missing.is_tag());
        assert!(!TagVar::parse(Some(b""), Some(b"0")).is_tag());
        assert_eq!(TagVar::parse(None, Some(b"0")).id(), b"");
    }

    #[test]
    fn slug_and_id() {
        let zero = TagVar::parse(Some(b"0"), None);
        assert_eq!(zero.as_bytes(), b"0");
        assert!(zero.is_tag());
        let news = TagVar::parse(Some(b"news"), None);
        assert_eq!(news.as_bytes(), b"news");
        assert!(news.is_tag());
        let id = TagVar::parse(None, Some(b"4"));
        assert_eq!(id.id(), b"4");
        assert!(id.is_tag());
        assert!(TagVar::parse(None, Some(b"00")).is_tag());
        assert_eq!(TagVar::parse(None, Some(b"00")).id(), b"0");
        assert!(TagVar::parse(None, Some(b"-4")).is_tag());
        assert_eq!(TagVar::parse(None, Some(b"-4")).id(), b"4");
        assert!(TagVar::parse(None, Some(b"abc")).is_tag());
        assert_eq!(TagVar::parse(None, Some(b"abc")).id(), b"0");
    }
}
