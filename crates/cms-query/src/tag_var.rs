//! The `tag`, `tag_id` and tag id-list query vars.

use php_value::PhpString;
use php_value::Value;
use php_value::ops::Collect;

/// Extra tag id lists after `parse_tax_query` (`contracts/query/tag.md`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TagLists<'a> {
    in_ids: &'a [&'a [u8]],
    not_in: &'a [&'a [u8]],
    and_ids: &'a [&'a [u8]],
}

impl<'a> TagLists<'a> {
    /// Empty lists (missing keys).
    #[must_use]
    pub const fn new() -> Self {
        Self {
            in_ids: &[],
            not_in: &[],
            and_ids: &[],
        }
    }

    /// The `tag__in` entries.
    #[must_use]
    pub const fn in_ids(mut self, ids: &'a [&'a [u8]]) -> Self {
        self.in_ids = ids;
        self
    }

    /// The `tag__not_in` entries.
    #[must_use]
    pub const fn not_in(mut self, ids: &'a [&'a [u8]]) -> Self {
        self.not_in = ids;
        self
    }

    /// The `tag__and` entries.
    #[must_use]
    pub const fn and_ids(mut self, ids: &'a [&'a [u8]]) -> Self {
        self.and_ids = ids;
        self
    }
}

/// Extra tag slug lists after `parse_tax_query` (`contracts/query/tag.md`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TagSlugLists<'a> {
    in_slugs: &'a [&'a [u8]],
    and_slugs: &'a [&'a [u8]],
}

impl<'a> TagSlugLists<'a> {
    /// Empty lists (missing keys).
    #[must_use]
    pub const fn new() -> Self {
        Self {
            in_slugs: &[],
            and_slugs: &[],
        }
    }

    /// The `tag_slug__in` entries.
    #[must_use]
    pub const fn in_slugs(mut self, slugs: &'a [&'a [u8]]) -> Self {
        self.in_slugs = slugs;
        self
    }

    /// The `tag_slug__and` entries.
    #[must_use]
    pub const fn and_slugs(mut self, slugs: &'a [&'a [u8]]) -> Self {
        self.and_slugs = slugs;
        self
    }
}

/// The parsed tag query vars (`contracts/query/tag.md`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TagVar {
    slug: Box<[u8]>,
    id: Box<[u8]>,
    in_ids: Box<[u8]>,
    not_in: Box<[u8]>,
    and_ids: Box<[u8]>,
    slug_in: Box<[u8]>,
    slug_and: Box<[u8]>,
    has_slug_in: bool,
    has_slug_and: bool,
}

impl TagVar {
    /// Parse `tag` and `tag_id` with empty id lists.
    #[must_use]
    pub fn parse(tag: Option<&[u8]>, tag_id: Option<&[u8]>) -> Self {
        Self::parse_lists(tag, tag_id, TagLists::new())
    }

    /// Parse `tag`, `tag_id` and id lists with empty slug lists.
    #[must_use]
    pub fn parse_lists(tag: Option<&[u8]>, tag_id: Option<&[u8]>, lists: TagLists<'_>) -> Self {
        Self::parse_slugs(tag, tag_id, lists, TagSlugLists::new())
    }

    /// Parse optional raw bytes the way `parse_tax_query` reads the keys.
    ///
    /// `tag` is stored as-is. `tag_id` stays empty when PHP-empty, otherwise
    /// `absint`. List ids are `absint`, unique and sorted. Slug lists are
    /// unique and sorted as supplied bytes. A nonempty slug, a non-empty
    /// `tag_id`, a nonempty id `__in` / `__and`, or a nonempty slug `__in` /
    /// `__and` is a tag archive. `__not_in` is not.
    #[must_use]
    pub fn parse_slugs(
        tag: Option<&[u8]>,
        tag_id: Option<&[u8]>,
        lists: TagLists<'_>,
        slugs: TagSlugLists<'_>,
    ) -> Self {
        let slug = tag.map(Box::from).unwrap_or_default();
        let raw_id = tag_id.unwrap_or(&[]);
        let id = if php_empty(raw_id) {
            Box::default()
        } else {
            absint(raw_id).to_string().into_bytes().into()
        };
        let in_ids = parse_ids(lists.in_ids);
        let not_in = parse_ids(lists.not_in);
        let and_ids = parse_ids(lists.and_ids);
        let slug_in = unique_slugs(slugs.in_slugs);
        let slug_and = unique_slugs(slugs.and_slugs);
        Self {
            slug,
            id,
            in_ids: join_ids(&in_ids),
            not_in: join_ids(&not_in),
            and_ids: join_ids(&and_ids),
            has_slug_in: !slug_in.is_empty(),
            has_slug_and: !slug_and.is_empty(),
            slug_in: join_slugs(&slug_in),
            slug_and: join_slugs(&slug_and),
        }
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

    /// The stored `tag__in` bytes after `absint` unique sort.
    #[must_use]
    pub fn in_ids(&self) -> &[u8] {
        &self.in_ids
    }

    /// The stored `tag__not_in` bytes after `absint` unique sort.
    #[must_use]
    pub fn not_in(&self) -> &[u8] {
        &self.not_in
    }

    /// The stored `tag__and` bytes after `absint` unique sort.
    #[must_use]
    pub fn and_ids(&self) -> &[u8] {
        &self.and_ids
    }

    /// The stored `tag_slug__in` bytes after unique sort.
    #[must_use]
    pub fn slug_in(&self) -> &[u8] {
        &self.slug_in
    }

    /// The stored `tag_slug__and` bytes after unique sort.
    #[must_use]
    pub fn slug_and(&self) -> &[u8] {
        &self.slug_and
    }

    /// Whether this is a tag archive (`is_tag`).
    #[must_use]
    pub fn is_tag(&self) -> bool {
        !self.slug.is_empty()
            || !self.id.is_empty()
            || !self.in_ids.is_empty()
            || !self.and_ids.is_empty()
            || self.has_slug_in
            || self.has_slug_and
    }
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

fn join_ids(ids: &[i64]) -> Box<[u8]> {
    ids.iter()
        .map(i64::to_string)
        .collect::<Vec<_>>()
        .join(",")
        .into_bytes()
        .into()
}

fn unique_slugs(items: &[&[u8]]) -> Vec<Box<[u8]>> {
    if items.is_empty() {
        return Vec::new();
    }
    let mut slugs: Vec<Box<[u8]>> = items.iter().copied().map(Box::from).collect();
    slugs.sort_unstable();
    slugs.dedup();
    slugs
}

fn join_slugs(slugs: &[Box<[u8]>]) -> Box<[u8]> {
    let mut out = Vec::new();
    for (index, slug) in slugs.iter().enumerate() {
        if index > 0 {
            out.push(b',');
        }
        out.extend_from_slice(slug);
    }
    out.into()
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
    use super::{TagLists, TagSlugLists, TagVar};

    #[test]
    fn missing_empty_and_zero_id() {
        let missing = TagVar::parse(None, None);
        assert_eq!(missing.as_bytes(), b"");
        assert_eq!(missing.id(), b"");
        assert_eq!(missing.in_ids(), b"");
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

    #[test]
    fn lists() {
        let inn = TagVar::parse_lists(None, None, TagLists::new().in_ids(&[b"3", b"1", b"1"]));
        assert_eq!(inn.in_ids(), b"1,3");
        assert!(inn.is_tag());
        let zero = TagVar::parse_lists(None, None, TagLists::new().in_ids(&[b"0"]));
        assert_eq!(zero.in_ids(), b"0");
        assert!(zero.is_tag());
        let not_in = TagVar::parse_lists(None, None, TagLists::new().not_in(&[b"2"]));
        assert_eq!(not_in.not_in(), b"2");
        assert!(!not_in.is_tag());
        let and_one = TagVar::parse_lists(None, None, TagLists::new().and_ids(&[b"-5"]));
        assert_eq!(and_one.and_ids(), b"5");
        assert_eq!(and_one.in_ids(), b"");
        assert!(and_one.is_tag());
        let slugs = TagVar::parse_slugs(
            None,
            None,
            TagLists::new(),
            TagSlugLists::new().in_slugs(&[b"news", b"news", b"art"]),
        );
        assert_eq!(slugs.slug_in(), b"art,news");
        assert!(slugs.is_tag());
        let and_slugs = TagVar::parse_slugs(
            None,
            None,
            TagLists::new(),
            TagSlugLists::new().and_slugs(&[b"b", b"a"]),
        );
        assert_eq!(and_slugs.slug_and(), b"a,b");
        assert!(and_slugs.is_tag());
        let empty_slug = TagVar::parse_slugs(
            None,
            None,
            TagLists::new(),
            TagSlugLists::new().in_slugs(&[b""]),
        );
        assert_eq!(empty_slug.slug_in(), b"");
        assert!(empty_slug.is_tag());
    }
}
