//! The `post_parent` and parent id-list query vars after fill.

use php_value::PhpString;
use php_value::Value;
use php_value::ops::Collect;
use php_value::ops::whole_numeric;

/// Parsed parent id and parent id lists (`contracts/query/parent-ids.md`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParentIds {
    parent: Option<i64>,
    in_ids: Box<[u8]>,
    not_in: Box<[u8]>,
}

impl ParentIds {
    /// Parse `post_parent`, `post_parent__in` and `post_parent__not_in`.
    ///
    /// A whole numeric scalar is PHP `(int)`. `__in` is `absint`, unique
    /// and sorted. `__not_in` is sorted as raw bytes, then `absint`.
    #[must_use]
    pub fn parse(parent: Option<&[u8]>, in_ids: &[&[u8]], not_in: &[&[u8]]) -> Self {
        Self {
            parent: parent
                .filter(|bytes| whole_numeric(bytes).is_some())
                .map(php_int),
            in_ids: join_ids(&unique_sorted(in_ids)),
            not_in: join_ids(&raw_sorted_absint(not_in)),
        }
    }

    /// The stored parent id when the scalar was numeric.
    #[must_use]
    pub const fn parent(&self) -> Option<i64> {
        self.parent
    }

    /// The stored `post_parent__in` integers, comma-separated.
    #[must_use]
    pub fn in_ids(&self) -> &[u8] {
        &self.in_ids
    }

    /// The stored `post_parent__not_in` integers, comma-separated.
    #[must_use]
    pub fn not_in(&self) -> &[u8] {
        &self.not_in
    }

    /// Whether a numeric `post_parent` was supplied.
    #[must_use]
    pub const fn is_parent(&self) -> bool {
        self.parent.is_some()
    }

    /// Whether `post_parent__in` has at least one entry.
    #[must_use]
    pub fn is_in(&self) -> bool {
        !self.in_ids.is_empty()
    }

    /// Whether `post_parent__not_in` has at least one entry.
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
    use super::ParentIds;

    #[test]
    fn numeric_and_lists() {
        let parsed = ParentIds::parse(Some(b"4"), &[], &[]);
        assert_eq!(parsed.parent(), Some(4));
        assert!(parsed.is_parent());
        assert_eq!(ParentIds::parse(Some(b"0"), &[], &[]).parent(), Some(0));
        assert!(ParentIds::parse(None, &[], &[]).parent().is_none());
        assert!(ParentIds::parse(Some(b"4x"), &[], &[]).parent().is_none());
        let lists = ParentIds::parse(None, &[b"3", b"1", b"1"], &[b"10", b"2"]);
        assert_eq!(lists.in_ids(), b"1,3");
        assert_eq!(lists.not_in(), b"10,2");
        assert!(lists.is_in());
        assert!(lists.is_not_in());
    }
}
