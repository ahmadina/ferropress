//! The `post__in` and `post__not_in` query vars after fill.

use php_value::PhpString;
use php_value::Value;
use php_value::ops::Collect;

/// Parsed post id lists (`contracts/query/post-ids.md`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PostIds {
    in_ids: Box<[u8]>,
    not_in: Box<[u8]>,
}

impl PostIds {
    /// Parse `post__in` and `post__not_in` the way `get_posts` stores them.
    ///
    /// `post__in` is `absint`, unique and numerically sorted.
    /// `post__not_in` is sorted as raw bytes, then `absint`.
    #[must_use]
    pub fn parse(in_ids: &[&[u8]], not_in: &[&[u8]]) -> Self {
        Self {
            in_ids: join_ids(&unique_sorted(in_ids)),
            not_in: join_ids(&raw_sorted_absint(not_in)),
        }
    }

    /// The stored `post__in` integers, comma-separated.
    #[must_use]
    pub fn in_ids(&self) -> &[u8] {
        &self.in_ids
    }

    /// The stored `post__not_in` integers, comma-separated.
    #[must_use]
    pub fn not_in(&self) -> &[u8] {
        &self.not_in
    }

    /// Whether `post__in` has at least one entry.
    #[must_use]
    pub fn is_in(&self) -> bool {
        !self.in_ids.is_empty()
    }

    /// Whether `post__not_in` has at least one entry.
    #[must_use]
    pub fn is_not_in(&self) -> bool {
        !self.not_in.is_empty()
    }
}

fn unique_sorted(items: &[&[u8]]) -> Vec<i64> {
    if items.is_empty() {
        return Vec::new();
    }
    let mut ids: Vec<i64> = items.iter().copied().map(absint).collect();
    ids.sort_unstable();
    ids.dedup();
    ids
}

fn raw_sorted_absint(items: &[&[u8]]) -> Vec<i64> {
    if items.is_empty() {
        return Vec::new();
    }
    let mut raw: Vec<&[u8]> = items.to_vec();
    raw.sort_unstable();
    raw.into_iter().map(absint).collect()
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

#[cfg(test)]
mod tests {
    use super::PostIds;

    #[test]
    fn empty_and_in_list() {
        let empty = PostIds::parse(&[], &[]);
        assert_eq!(empty.in_ids(), b"");
        assert_eq!(empty.not_in(), b"");
        assert!(!empty.is_in());
        assert!(!empty.is_not_in());
        let inn = PostIds::parse(&[b"3", b"1", b"1", b"-2"], &[]);
        assert_eq!(inn.in_ids(), b"1,2,3");
        assert!(inn.is_in());
        assert_eq!(PostIds::parse(&[b"0"], &[]).in_ids(), b"0");
    }

    #[test]
    fn not_in_keeps_duplicates_after_raw_sort() {
        let parsed = PostIds::parse(&[], &[b"10", b"2", b"2"]);
        assert_eq!(parsed.not_in(), b"10,2,2");
        assert!(parsed.is_not_in());
        assert!(!parsed.is_in());
    }
}
