//! `posts_per_page` and `nopaging` after `get_posts` fill.

use php_value::PhpString;
use php_value::Value;
use php_value::ops::Collect;
use php_value::ops::loose_equals;

/// Resolved posts-per-page and nopaging (`contracts/query/page-limit.md`,
/// `contracts/query/feed-limit.md`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PageLimit {
    per_page: i64,
    comments: i64,
    nopaging: bool,
}

impl PageLimit {
    /// Fill `posts_per_page` from the injected option, `showposts`, and
    /// archive override, then derive `nopaging` and clamp.
    ///
    /// `listing` is archive or search. Feed `posts_per_rss` is not applied.
    #[must_use]
    pub fn resolve(
        count: Option<&[u8]>,
        showposts: Option<&[u8]>,
        archive_page: Option<&[u8]>,
        nopaging: Option<&[u8]>,
        option: &[u8],
        listing: bool,
    ) -> Self {
        let shown = showposts
            .filter(|bytes| php_truthy(bytes))
            .map(|bytes| php_int(bytes).to_string().into_bytes());
        let mut raw = match count {
            Some(bytes) if !php_empty(bytes) => bytes,
            _ => option,
        };
        if let Some(bytes) = shown.as_deref() {
            raw = bytes;
        }
        if listing
            && let Some(archive) = archive_page
            && !loosely_int(archive, 0)
        {
            raw = archive;
        }
        let nopaging = match nopaging {
            Some(bytes) => php_truthy(bytes),
            None => loosely_int(raw, -1),
        };
        Self {
            per_page: clamp(php_int(raw)),
            comments: 0,
            nopaging,
        }
    }

    /// Replace `posts_per_page` with `posts_per_rss` and force paging on.
    ///
    /// Empty `posts_per_rss` uses the injected option. The count is clamped
    /// the same way as [`Self::resolve`].
    #[must_use]
    pub fn for_feed(self, posts_per_rss: Option<&[u8]>, option: &[u8]) -> Self {
        let raw = match posts_per_rss {
            Some(bytes) if !php_empty(bytes) => bytes,
            _ => option,
        };
        Self {
            per_page: clamp(php_int(raw)),
            nopaging: false,
            comments: self.comments,
        }
    }

    /// Fill `comments_per_page` from the injected option when missing or `0`.
    #[must_use]
    pub fn with_comments(self, comments: Option<&[u8]>, option: &[u8]) -> Self {
        let raw = match comments {
            Some(bytes) if !php_empty(bytes) && !loosely_int(bytes, 0) => bytes,
            _ => option,
        };
        Self {
            comments: php_int(raw),
            ..self
        }
    }

    /// The stored `posts_per_page` after `(int)` and the clamp.
    #[must_use]
    pub const fn per_page(self) -> i64 {
        self.per_page
    }

    /// The stored `comments_per_page` after PHP `(int)`.
    #[must_use]
    pub const fn comments_per_page(self) -> i64 {
        self.comments
    }

    /// Whether paging is off (`nopaging` is PHP-truthy, or derived from `-1`).
    #[must_use]
    pub const fn is_nopaging(self) -> bool {
        self.nopaging
    }
}

fn clamp(per_page: i64) -> i64 {
    if per_page < -1 {
        per_page.saturating_abs()
    } else if per_page == 0 {
        1
    } else {
        per_page
    }
}

fn php_empty(bytes: &[u8]) -> bool {
    bytes.is_empty() || bytes == b"0"
}

fn php_truthy(bytes: &[u8]) -> bool {
    let value = Value::from(PhpString::from(bytes));
    let mut cx = Collect::default();
    value.to_bool(&mut cx).unwrap_or_default()
}

fn php_int(bytes: &[u8]) -> i64 {
    let value = Value::from(PhpString::from(bytes));
    let mut cx = Collect::default();
    value.to_int(&mut cx).unwrap_or_default()
}

fn loosely_int(bytes: &[u8], number: i64) -> bool {
    let left = Value::from(PhpString::from(bytes));
    let right = Value::from(number);
    let cx = Collect::default();
    loose_equals(&left, &right, &cx).unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::PageLimit;

    #[test]
    fn empty_uses_option_then_clamp() {
        let parsed = PageLimit::resolve(None, None, None, None, b"10", false);
        assert_eq!(parsed.per_page(), 10);
        assert!(!parsed.is_nopaging());
        assert_eq!(
            PageLimit::resolve(Some(b""), None, None, None, b"10", false).per_page(),
            10
        );
        assert_eq!(
            PageLimit::resolve(Some(b"0"), None, None, None, b"10", false).per_page(),
            10
        );
        assert_eq!(
            PageLimit::resolve(None, None, None, None, b"", false).per_page(),
            1
        );
    }

    #[test]
    fn showposts_and_archive_override() {
        let shown = PageLimit::resolve(Some(b"10"), Some(b"3"), None, None, b"10", false);
        assert_eq!(shown.per_page(), 3);
        assert_eq!(
            PageLimit::resolve(Some(b"10"), Some(b"0"), None, None, b"10", false).per_page(),
            10
        );
        let listing = PageLimit::resolve(Some(b"10"), None, Some(b"4"), None, b"10", true);
        assert_eq!(listing.per_page(), 4);
        assert_eq!(
            PageLimit::resolve(Some(b"10"), None, Some(b"4"), None, b"10", false).per_page(),
            10
        );
        assert_eq!(
            PageLimit::resolve(Some(b"10"), None, Some(b"0"), None, b"10", true).per_page(),
            10
        );
    }

    #[test]
    fn nopaging_and_clamp() {
        let all = PageLimit::resolve(Some(b"-1"), None, None, None, b"10", false);
        assert_eq!(all.per_page(), -1);
        assert!(all.is_nopaging());
        let kept = PageLimit::resolve(Some(b"10"), None, None, Some(b"1"), b"10", false);
        assert_eq!(kept.per_page(), 10);
        assert!(kept.is_nopaging());
        assert!(
            !PageLimit::resolve(Some(b"10"), None, None, Some(b"0"), b"10", false).is_nopaging()
        );
        assert_eq!(
            PageLimit::resolve(Some(b"-5"), None, None, None, b"10", false).per_page(),
            5
        );
        assert_eq!(
            PageLimit::resolve(Some(b"00"), None, None, None, b"10", false).per_page(),
            1
        );
    }

    #[test]
    fn feed_overrides_and_comments_fill() {
        let all = PageLimit::resolve(Some(b"-1"), None, None, None, b"10", false);
        let feed = all.for_feed(Some(b"5"), b"7");
        assert_eq!(feed.per_page(), 5);
        assert!(!feed.is_nopaging());
        assert_eq!(all.for_feed(None, b"7").per_page(), 7);
        assert_eq!(all.with_comments(None, b"50").comments_per_page(), 50);
        assert_eq!(
            all.with_comments(Some(b"12"), b"50").comments_per_page(),
            12
        );
        assert_eq!(all.with_comments(Some(b""), b"50").comments_per_page(), 50);
        assert_eq!(all.comments_per_page(), 0);
    }
}
