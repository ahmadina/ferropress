//! The `cat`, `category_name` and category id-list query vars.

use php_value::PhpString;
use php_value::Value;
use php_value::ops::Collect;

/// Extra category id lists after `parse_tax_query` (`contracts/query/category.md`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CategoryLists<'a> {
    in_ids: &'a [&'a [u8]],
    not_in: &'a [&'a [u8]],
    and_ids: &'a [&'a [u8]],
}

impl<'a> CategoryLists<'a> {
    /// Empty lists (missing keys).
    #[must_use]
    pub const fn new() -> Self {
        Self {
            in_ids: &[],
            not_in: &[],
            and_ids: &[],
        }
    }

    /// The `category__in` entries.
    #[must_use]
    pub const fn in_ids(mut self, ids: &'a [&'a [u8]]) -> Self {
        self.in_ids = ids;
        self
    }

    /// The `category__not_in` entries.
    #[must_use]
    pub const fn not_in(mut self, ids: &'a [&'a [u8]]) -> Self {
        self.not_in = ids;
        self
    }

    /// The `category__and` entries.
    #[must_use]
    pub const fn and_ids(mut self, ids: &'a [&'a [u8]]) -> Self {
        self.and_ids = ids;
        self
    }
}

/// The parsed category query vars (`contracts/query/category.md`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CategoryVar {
    value: Box<[u8]>,
    name: Box<[u8]>,
    in_ids: Box<[u8]>,
    not_in: Box<[u8]>,
    and_ids: Box<[u8]>,
    category: bool,
}

impl CategoryVar {
    /// Parse `cat` and `category_name` with empty id lists.
    #[must_use]
    pub fn parse(cat: Option<&[u8]>, name: Option<&[u8]>) -> Self {
        Self::parse_lists(cat, name, CategoryLists::new())
    }

    /// Parse optional raw bytes the way `parse_tax_query` reads the keys.
    ///
    /// Digits, comma and minus are kept on `cat`. A PHP-nonempty
    /// `category_name` is stored as its last path segment. List ids are
    /// `absint`, unique and sorted. A one-element `category__and` moves onto
    /// `category__in`. Any positive `cat` id, a PHP-nonempty original name, or
    /// a nonempty `__in` / `__and` list is a category archive. `__not_in` is
    /// not.
    #[must_use]
    pub fn parse_lists(cat: Option<&[u8]>, name: Option<&[u8]>, lists: CategoryLists<'_>) -> Self {
        let raw_name = name.map(Box::from).unwrap_or_default();
        let from_name = !php_empty(&raw_name);
        let name = if from_name {
            crate::basename::wp_basename(&raw_name)
        } else {
            raw_name
        };
        let (in_ids, not_in, and_ids) = normalize_lists(lists);
        let from_lists = !in_ids.is_empty() || !and_ids.is_empty();
        let filtered = cat.map(keep_id_list).unwrap_or_default();
        if php_empty(&filtered) {
            return Self {
                value: filtered,
                category: from_name || from_lists,
                name,
                in_ids: join_ids(&in_ids),
                not_in: join_ids(&not_in),
                and_ids: join_ids(&and_ids),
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
            category: from_ids || from_name || from_lists,
            name,
            in_ids: join_ids(&in_ids),
            not_in: join_ids(&not_in),
            and_ids: join_ids(&and_ids),
        }
    }

    /// The stored `cat` bytes after filtering and id sorting.
    #[must_use]
    pub fn as_bytes(&self) -> &[u8] {
        &self.value
    }

    /// The stored `category_name` bytes after taking the last path segment.
    #[must_use]
    pub fn name(&self) -> &[u8] {
        &self.name
    }

    /// The stored `category__in` bytes after `absint` unique sort.
    #[must_use]
    pub fn in_ids(&self) -> &[u8] {
        &self.in_ids
    }

    /// The stored `category__not_in` bytes after `absint` unique sort.
    #[must_use]
    pub fn not_in(&self) -> &[u8] {
        &self.not_in
    }

    /// The stored `category__and` bytes after remap and `absint` unique sort.
    #[must_use]
    pub fn and_ids(&self) -> &[u8] {
        &self.and_ids
    }

    /// Whether this is a category archive (`is_category`).
    #[must_use]
    pub const fn is_category(&self) -> bool {
        self.category
    }
}

fn normalize_lists(lists: CategoryLists<'_>) -> (Vec<i64>, Vec<i64>, Vec<i64>) {
    let mut in_ids = parse_ids(lists.in_ids);
    let not_in = parse_ids(lists.not_in);
    let and_ids = if lists.and_ids.len() == 1 {
        in_ids.push(absint(lists.and_ids[0]));
        in_ids.sort_unstable();
        in_ids.dedup();
        Vec::new()
    } else {
        parse_ids(lists.and_ids)
    };
    (in_ids, not_in, and_ids)
}

fn parse_ids(items: &[&[u8]]) -> Vec<i64> {
    if items.is_empty() {
        return Vec::new();
    }
    let mut ids: Vec<i64> = items.iter().copied().map(absint).collect();
    ids.sort_unstable();
    ids.dedup();
    ids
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
    use super::{CategoryLists, CategoryVar};

    #[test]
    fn missing_empty_and_zero() {
        let missing = CategoryVar::parse(None, None);
        assert_eq!(missing.as_bytes(), b"");
        assert_eq!(missing.name(), b"");
        assert_eq!(missing.in_ids(), b"");
        assert!(!missing.is_category());
        assert!(!CategoryVar::parse(Some(b"0"), None).is_category());
        assert!(!CategoryVar::parse(None, Some(b"0")).is_category());
    }

    #[test]
    fn lists() {
        let inn =
            CategoryVar::parse_lists(None, None, CategoryLists::new().in_ids(&[b"3", b"1", b"1"]));
        assert_eq!(inn.in_ids(), b"1,3");
        assert!(inn.is_category());
        let zero = CategoryVar::parse_lists(None, None, CategoryLists::new().in_ids(&[b"0"]));
        assert_eq!(zero.in_ids(), b"0");
        assert!(zero.is_category());
        let not_in = CategoryVar::parse_lists(None, None, CategoryLists::new().not_in(&[b"2"]));
        assert_eq!(not_in.not_in(), b"2");
        assert!(!not_in.is_category());
        let and_two =
            CategoryVar::parse_lists(None, None, CategoryLists::new().and_ids(&[b"2", b"1"]));
        assert_eq!(and_two.and_ids(), b"1,2");
        assert!(and_two.is_category());
        let and_one = CategoryVar::parse_lists(None, None, CategoryLists::new().and_ids(&[b"-5"]));
        assert_eq!(and_one.in_ids(), b"5");
        assert_eq!(and_one.and_ids(), b"");
        assert!(and_one.is_category());
    }

    #[test]
    fn hierarchical_name_uses_last_segment() {
        let path = CategoryVar::parse(None, Some(b"news/child"));
        assert_eq!(path.name(), b"child");
        assert!(path.is_category());
        let zero_leaf = CategoryVar::parse(None, Some(b"news/0"));
        assert_eq!(zero_leaf.name(), b"0");
        assert!(zero_leaf.is_category());
        assert_eq!(CategoryVar::parse(None, Some(b"0")).name(), b"0");
        assert!(!CategoryVar::parse(None, Some(b"0")).is_category());
    }
}
