//! The `cat` query var after `parse_query` / `parse_tax_query`.

use php_value::PhpString;
use php_value::Value;
use php_value::ops::Collect;

/// The parsed `cat` query var (`contracts/query/category.md`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CategoryVar {
    value: Box<[u8]>,
    category: bool,
}

impl CategoryVar {
    /// Parse optional raw bytes the way `parse_query` reads `cat`.
    ///
    /// Digits, comma and minus are kept. A PHP-empty result is stored as-is.
    /// Otherwise ids are `(int)`, sorted, and joined. Any positive id is a
    /// category archive.
    #[must_use]
    pub fn parse(raw: Option<&[u8]>) -> Self {
        let filtered = raw.map(keep_id_list).unwrap_or_default();
        if php_empty(&filtered) {
            return Self {
                value: filtered,
                category: false,
            };
        }
        let mut ids: Vec<i64> = filtered
            .split(|byte| *byte == b',')
            .filter(|piece| !piece.is_empty())
            .map(php_int)
            .collect();
        ids.sort_unstable();
        let category = ids.iter().any(|id| *id > 0);
        Self {
            value: join_ids(&ids),
            category,
        }
    }

    /// The stored `cat` bytes after filtering and id sorting.
    #[must_use]
    pub fn as_bytes(&self) -> &[u8] {
        &self.value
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
        let missing = CategoryVar::parse(None);
        assert_eq!(missing.as_bytes(), b"");
        assert!(!missing.is_category());
        assert!(!CategoryVar::parse(Some(b"0")).is_category());
        assert_eq!(CategoryVar::parse(Some(b"0")).as_bytes(), b"0");
        assert!(!CategoryVar::parse(Some(b"abc")).is_category());
        assert!(!CategoryVar::parse(Some(b"00")).is_category());
        assert_eq!(CategoryVar::parse(Some(b"00")).as_bytes(), b"0");
    }

    #[test]
    fn positives_and_negatives() {
        let one = CategoryVar::parse(Some(b"1"));
        assert_eq!(one.as_bytes(), b"1");
        assert!(one.is_category());
        assert!(!CategoryVar::parse(Some(b"-1")).is_category());
        assert_eq!(CategoryVar::parse(Some(b"-1")).as_bytes(), b"-1");
        let mixed = CategoryVar::parse(Some(b"3,1,2"));
        assert_eq!(mixed.as_bytes(), b"1,2,3");
        assert!(mixed.is_category());
        let both = CategoryVar::parse(Some(b"1,-2"));
        assert_eq!(both.as_bytes(), b"-2,1");
        assert!(both.is_category());
        assert_eq!(CategoryVar::parse(Some(b"a1b,-2")).as_bytes(), b"-2,1");
    }
}
