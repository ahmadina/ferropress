//! The `cat` and `category_name` query vars after `parse_query`.

use php_value::PhpString;
use php_value::Value;
use php_value::ops::Collect;

/// The parsed category query vars (`contracts/query/category.md`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CategoryVar {
    value: Box<[u8]>,
    name: Box<[u8]>,
    category: bool,
}

impl CategoryVar {
    /// Parse optional raw bytes the way `parse_query` reads the two keys.
    ///
    /// Digits, comma and minus are kept on `cat`. A PHP-empty result is stored
    /// as-is; otherwise ids are `(int)`, sorted, and joined. `category_name`
    /// is stored as-is. Any positive id or a PHP-nonempty name is a category
    /// archive.
    #[must_use]
    pub fn parse(cat: Option<&[u8]>, name: Option<&[u8]>) -> Self {
        let name = name.map(Box::from).unwrap_or_default();
        let from_name = !php_empty(&name);
        let filtered = cat.map(keep_id_list).unwrap_or_default();
        if php_empty(&filtered) {
            return Self {
                value: filtered,
                category: from_name,
                name,
            };
        }
        let mut ids: Vec<i64> = filtered
            .split(|byte| *byte == b',')
            .filter(|piece| !piece.is_empty())
            .map(php_int)
            .collect();
        ids.sort_unstable();
        let from_ids = ids.iter().any(|id| *id > 0);
        Self {
            value: join_ids(&ids),
            category: from_ids || from_name,
            name,
        }
    }

    /// The stored `cat` bytes after filtering and id sorting.
    #[must_use]
    pub fn as_bytes(&self) -> &[u8] {
        &self.value
    }

    /// The stored `category_name` bytes (not trimmed).
    #[must_use]
    pub fn name(&self) -> &[u8] {
        &self.name
    }

    /// Whether this is a category archive (`is_category`).
    #[must_use]
    pub const fn is_category(&self) -> bool {
        self.category
    }
}

fn keep_id_list(bytes: &[u8]) -> Box<[u8]> {
    bytes
        .iter()
        .copied()
        .filter(|byte| byte.is_ascii_digit() || *byte == b',' || *byte == b'-')
        .collect()
}

fn join_ids(ids: &[i64]) -> Box<[u8]> {
    ids.iter()
        .map(i64::to_string)
        .collect::<Vec<_>>()
        .join(",")
        .into_bytes()
        .into()
}

fn php_empty(bytes: &[u8]) -> bool {
    bytes.is_empty() || bytes == b"0"
}

fn php_int(bytes: &[u8]) -> i64 {
    let value = Value::from(PhpString::from(bytes));
    let mut cx = Collect::default();
    value.to_int(&mut cx).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::CategoryVar;

    #[test]
    fn missing_empty_and_zero() {
        let missing = CategoryVar::parse(None, None);
        assert_eq!(missing.as_bytes(), b"");
        assert_eq!(missing.name(), b"");
        assert!(!missing.is_category());
        assert!(!CategoryVar::parse(Some(b"0"), None).is_category());
        assert_eq!(CategoryVar::parse(Some(b"0"), None).as_bytes(), b"0");
        assert!(!CategoryVar::parse(Some(b"abc"), None).is_category());
        assert!(!CategoryVar::parse(Some(b"00"), None).is_category());
        assert_eq!(CategoryVar::parse(Some(b"00"), None).as_bytes(), b"0");
        assert!(!CategoryVar::parse(None, Some(b"0")).is_category());
        assert_eq!(CategoryVar::parse(None, Some(b"0")).name(), b"0");
    }

    #[test]
    fn positives_negatives_and_name() {
        let one = CategoryVar::parse(Some(b"1"), None);
        assert_eq!(one.as_bytes(), b"1");
        assert!(one.is_category());
        assert!(!CategoryVar::parse(Some(b"-1"), None).is_category());
        assert_eq!(CategoryVar::parse(Some(b"-1"), None).as_bytes(), b"-1");
        let mixed = CategoryVar::parse(Some(b"3,1,2"), None);
        assert_eq!(mixed.as_bytes(), b"1,2,3");
        assert!(mixed.is_category());
        let both = CategoryVar::parse(Some(b"1,-2"), None);
        assert_eq!(both.as_bytes(), b"-2,1");
        assert!(both.is_category());
        assert_eq!(
            CategoryVar::parse(Some(b"a1b,-2"), None).as_bytes(),
            b"-2,1"
        );
        let named = CategoryVar::parse(Some(b"-1"), Some(b" news "));
        assert_eq!(named.name(), b" news ");
        assert!(named.is_category());
        assert!(CategoryVar::parse(None, Some(b"00")).is_category());
    }
}
