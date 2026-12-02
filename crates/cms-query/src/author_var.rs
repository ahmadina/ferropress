//! The `author` and `author_name` query vars after `parse_query`.

use php_value::PhpString;
use php_value::Value;
use php_value::ops::Collect;
use php_value::ops::loose_equals;

/// Extra author id lists after `get_posts` fill (`contracts/query/author-ids.md`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AuthorLists<'a> {
    in_ids: &'a [&'a [u8]],
    not_in: &'a [&'a [u8]],
}

impl<'a> AuthorLists<'a> {
    /// Empty lists (missing keys).
    #[must_use]
    pub const fn new() -> Self {
        Self {
            in_ids: &[],
            not_in: &[],
        }
    }

    /// The `author__in` entries.
    #[must_use]
    pub const fn in_ids(mut self, ids: &'a [&'a [u8]]) -> Self {
        self.in_ids = ids;
        self
    }

    /// The `author__not_in` entries.
    #[must_use]
    pub const fn not_in(mut self, ids: &'a [&'a [u8]]) -> Self {
        self.not_in = ids;
        self
    }
}

/// The parsed author query vars (`contracts/query/author.md`,
/// `contracts/query/author-ids.md`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AuthorVar {
    ids: Box<[u8]>,
    name: Box<[u8]>,
    in_ids: Box<[u8]>,
    not_in: Box<[u8]>,
}

impl AuthorVar {
    /// Parse optional raw bytes the way `parse_query` reads the two keys.
    ///
    /// `author` keeps digits, comma and minus. `author_name` is stored as-is.
    /// Author id lists are filled from the `author` string.
    #[must_use]
    pub fn parse(author: Option<&[u8]>, name: Option<&[u8]>) -> Self {
        Self::parse_lists(author, name, AuthorLists::new())
    }

    /// Parse `author`, `author_name`, `author__in` and `author__not_in`.
    ///
    /// A nonempty `author` string is split into the lists. Both lists are
    /// then `absint`, unique and sorted.
    #[must_use]
    pub fn parse_lists(author: Option<&[u8]>, name: Option<&[u8]>, lists: AuthorLists<'_>) -> Self {
        let ids = author.map(keep_id_list).unwrap_or_default();
        let (in_ids, not_in) = merge_lists(&ids, lists);
        Self {
            ids,
            name: name.map(Box::from).unwrap_or_default(),
            in_ids: join_ids(&in_ids),
            not_in: join_ids(&not_in),
        }
    }

    /// A non-scalar `author` stores empty id bytes. `author_name` is still a scalar.
    #[must_use]
    pub fn parse_non_scalar(name: Option<&[u8]>) -> Self {
        Self::parse(None, name)
    }

    /// The stored `author` bytes after the id-list filter.
    #[must_use]
    pub fn as_bytes(&self) -> &[u8] {
        &self.ids
    }

    /// The stored `author_name` bytes (not trimmed).
    #[must_use]
    pub fn name(&self) -> &[u8] {
        &self.name
    }

    /// The stored `author__in` integers, comma-separated.
    #[must_use]
    pub fn in_ids(&self) -> &[u8] {
        &self.in_ids
    }

    /// The stored `author__not_in` integers, comma-separated.
    #[must_use]
    pub fn not_in(&self) -> &[u8] {
        &self.not_in
    }

    /// Whether this is an author archive (`is_author`).
    #[must_use]
    pub fn is_author(&self) -> bool {
        author_ids(&self.ids) || !self.name.is_empty()
    }
}

fn merge_lists(author: &[u8], lists: AuthorLists<'_>) -> (Vec<i64>, Vec<i64>) {
    let mut in_ids: Vec<i64> = lists.in_ids.iter().copied().map(absint).collect();
    let mut not_in: Vec<i64> = lists.not_in.iter().copied().map(absint).collect();
    if author_ids(author) {
        for id in split_authors(author) {
            if id > 0 {
                in_ids.push(id);
            } else {
                not_in.push(id.saturating_abs());
            }
        }
    }
    in_ids.sort_unstable();
    in_ids.dedup();
    not_in.sort_unstable();
    not_in.dedup();
    (in_ids, not_in)
}

fn split_authors(bytes: &[u8]) -> Vec<i64> {
    let mut ids: Vec<i64> = bytes
        .split(|byte| *byte == b',' || byte.is_ascii_whitespace())
        .filter(|piece| !piece.is_empty())
        .map(php_int)
        .collect();
    ids.sort_unstable();
    ids.dedup();
    ids
}

fn join_ids(ids: &[i64]) -> Box<[u8]> {
    ids.iter()
        .map(i64::to_string)
        .collect::<Vec<_>>()
        .join(",")
        .into_bytes()
        .into()
}

fn absint(bytes: &[u8]) -> i64 {
    php_int(bytes).saturating_abs()
}

fn php_int(bytes: &[u8]) -> i64 {
    let value = Value::from(PhpString::from(bytes));
    let mut cx = Collect::default();
    value.to_int(&mut cx).unwrap_or_default()
}

fn keep_id_list(bytes: &[u8]) -> Box<[u8]> {
    bytes
        .iter()
        .copied()
        .filter(|byte| byte.is_ascii_digit() || *byte == b',' || *byte == b'-')
        .collect()
}

fn author_ids(bytes: &[u8]) -> bool {
    !php_empty(bytes) && !loosely_zero(bytes)
}

fn php_empty(bytes: &[u8]) -> bool {
    bytes.is_empty() || bytes == b"0"
}

fn loosely_zero(bytes: &[u8]) -> bool {
    let zero = Value::from("0");
    let value = Value::from(PhpString::from(bytes));
    let cx = Collect::default();
    loose_equals(&zero, &value, &cx).unwrap_or(true)
}

#[cfg(test)]
mod tests {
    use super::AuthorVar;

    #[test]
    fn missing_empty_and_zero() {
        let missing = AuthorVar::parse(None, None);
        assert_eq!(missing.as_bytes(), b"");
        assert_eq!(missing.name(), b"");
        assert!(!missing.is_author());
        assert!(!AuthorVar::parse(Some(b""), None).is_author());
        assert!(!AuthorVar::parse(Some(b"0"), None).is_author());
        assert!(!AuthorVar::parse(Some(b"00"), None).is_author());
        assert!(!AuthorVar::parse(Some(b"abc"), None).is_author());
    }

    #[test]
    fn lists_and_name() {
        let ids = AuthorVar::parse(Some(b"1,2"), None);
        assert_eq!(ids.as_bytes(), b"1,2");
        assert!(ids.is_author());
        assert!(AuthorVar::parse(Some(b"-3"), None).is_author());
        assert!(AuthorVar::parse(Some(b"01"), None).is_author());
        assert_eq!(AuthorVar::parse(Some(b"a1b,c2"), None).as_bytes(), b"1,2");
        assert!(AuthorVar::parse(Some(b"0,1"), None).is_author());
        assert!(!AuthorVar::parse(Some(b"-0"), None).is_author());
        let named = AuthorVar::parse(Some(b"0"), Some(b" alice "));
        assert_eq!(named.name(), b" alice ");
        assert!(named.is_author());
        assert!(AuthorVar::parse(None, Some(b"0")).is_author());
    }

    #[test]
    fn author_string_fills_id_lists() {
        let parsed = AuthorVar::parse(Some(b"1,-2"), None);
        assert_eq!(parsed.in_ids(), b"1");
        assert_eq!(parsed.not_in(), b"2");
        assert_eq!(AuthorVar::parse(Some(b"0"), None).in_ids(), b"");
    }
}
