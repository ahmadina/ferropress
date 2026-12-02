//! The `feed`, `embed`, `tb` and `paged` query vars after `parse_query`.

use php_value::PhpString;
use php_value::Value;
use php_value::ops::Collect;

/// The parsed view query vars (`contracts/query/view.md`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ViewVar {
    feed: Box<[u8]>,
    embed: Box<[u8]>,
    trackback: Box<[u8]>,
    paged: i64,
}

impl ViewVar {
    /// Parse optional raw bytes the way `parse_query` reads the four keys.
    ///
    /// `feed`, `embed` and `tb` are stored as-is. `paged` is `absint`.
    #[must_use]
    pub fn parse(
        feed: Option<&[u8]>,
        embed: Option<&[u8]>,
        trackback: Option<&[u8]>,
        paged: Option<&[u8]>,
    ) -> Self {
        Self {
            feed: feed.map(Box::from).unwrap_or_default(),
            embed: embed.map(Box::from).unwrap_or_default(),
            trackback: trackback.map(Box::from).unwrap_or_default(),
            paged: paged.map_or(0, absint),
        }
    }

    /// The stored `feed` bytes.
    #[must_use]
    pub fn feed(&self) -> &[u8] {
        &self.feed
    }

    /// The stored `embed` bytes.
    #[must_use]
    pub fn embed(&self) -> &[u8] {
        &self.embed
    }

    /// The stored `tb` bytes.
    #[must_use]
    pub fn trackback(&self) -> &[u8] {
        &self.trackback
    }

    /// The stored `paged` integer after `absint`.
    #[must_use]
    pub const fn paged(&self) -> i64 {
        self.paged
    }

    /// Whether this is a feed request (`feed` is not empty).
    #[must_use]
    pub fn is_feed(&self) -> bool {
        !self.feed.is_empty()
    }

    /// Whether this is an embed request (`embed` is not empty).
    #[must_use]
    pub fn is_embed(&self) -> bool {
        !self.embed.is_empty()
    }

    /// Whether this is a trackback request (`tb` is not empty).
    #[must_use]
    pub fn is_trackback(&self) -> bool {
        !self.trackback.is_empty()
    }

    /// Whether this is a paged request (`paged` greater than 1).
    #[must_use]
    pub const fn is_paged(&self) -> bool {
        self.paged > 1
    }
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
    use super::ViewVar;

    #[test]
    fn missing_empty_and_zero_page() {
        let missing = ViewVar::parse(None, None, None, None);
        assert_eq!(missing.feed(), b"");
        assert!(!missing.is_feed());
        assert!(!missing.is_embed());
        assert!(!missing.is_trackback());
        assert!(!missing.is_paged());
        assert_eq!(missing.paged(), 0);
        let empty = ViewVar::parse(Some(b""), Some(b""), Some(b""), Some(b""));
        assert!(!empty.is_feed());
        assert!(!empty.is_embed());
        assert!(!empty.is_trackback());
        assert!(!empty.is_paged());
        assert!(!ViewVar::parse(None, None, None, Some(b"1")).is_paged());
    }

    #[test]
    fn present_strings_and_pages() {
        let feed = ViewVar::parse(Some(b"rss2"), None, None, None);
        assert_eq!(feed.feed(), b"rss2");
        assert!(feed.is_feed());
        assert!(ViewVar::parse(Some(b"0"), None, None, None).is_feed());
        let embed = ViewVar::parse(None, Some(b" true "), None, None);
        assert_eq!(embed.embed(), b" true ");
        assert!(embed.is_embed());
        let tb = ViewVar::parse(None, None, Some(b"1"), None);
        assert_eq!(tb.trackback(), b"1");
        assert!(tb.is_trackback());
        let paged = ViewVar::parse(None, None, None, Some(b"-3"));
        assert_eq!(paged.paged(), 3);
        assert!(paged.is_paged());
        assert_eq!(ViewVar::parse(None, None, None, Some(b"2abc")).paged(), 2);
    }
}
