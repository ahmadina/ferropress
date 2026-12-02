//! The `feed`, `embed`, `tb` and `paged` query vars after `parse_query`.

use php_value::PhpString;
use php_value::Value;
use php_value::ops::Collect;

/// ASCII needle `parse_query` strips from `feed`.
const COMMENTS_MARK: &[u8] = b"comments-";

/// The parsed view query vars (`contracts/query/view.md`,
/// `contracts/query/comment-feed.md`, `contracts/query/embed.md`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ViewVar {
    feed: Box<[u8]>,
    embed: Box<[u8]>,
    trackback: Box<[u8]>,
    withcomments: Box<[u8]>,
    paged: i64,
    feed_flag: bool,
}

impl ViewVar {
    /// Parse optional raw bytes the way `parse_query` reads the view keys.
    ///
    /// `feed`, `embed` and `tb` are stored as-is, then `comments-` is stripped
    /// from `feed`. `paged` is `absint`. `is_feed` uses the raw `feed`.
    #[must_use]
    pub fn parse(
        feed: Option<&[u8]>,
        embed: Option<&[u8]>,
        trackback: Option<&[u8]>,
        paged: Option<&[u8]>,
        withcomments: Option<&[u8]>,
    ) -> Self {
        let raw_feed = feed.unwrap_or(&[]);
        let feed_flag = !raw_feed.is_empty();
        let (feed, withcomments) = rewrite_comments(raw_feed, withcomments);
        Self {
            feed,
            embed: embed.map(Box::from).unwrap_or_default(),
            trackback: trackback.map(Box::from).unwrap_or_default(),
            withcomments,
            paged: paged.map_or(0, absint),
            feed_flag,
        }
    }

    /// A non-scalar `paged` stores `0`. Other view keys stay scalars.
    #[must_use]
    pub fn parse_non_scalar_paged(
        feed: Option<&[u8]>,
        embed: Option<&[u8]>,
        trackback: Option<&[u8]>,
        withcomments: Option<&[u8]>,
    ) -> Self {
        Self::parse(feed, embed, trackback, None, withcomments)
    }

    /// The stored `feed` bytes after a `comments-` rewrite.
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

    /// The stored `withcomments` bytes after rewrite.
    #[must_use]
    pub fn withcomments(&self) -> &[u8] {
        &self.withcomments
    }

    /// The stored `paged` integer after `absint`.
    #[must_use]
    pub const fn paged(&self) -> i64 {
        self.paged
    }

    /// Whether this is a feed request (raw `feed` was not empty).
    #[must_use]
    pub const fn is_feed(&self) -> bool {
        self.feed_flag
    }

    /// Whether the `embed` key was nonempty before the singular/404 correction.
    #[must_use]
    pub fn is_embed(&self) -> bool {
        !self.embed.is_empty()
    }

    /// Whether this is an embed request after the singular/404 correction.
    ///
    /// A nonempty `embed` is kept only when the query is singular or a 404
    /// (`contracts/query/embed.md`).
    #[must_use]
    pub fn is_embed_for(&self, singular: bool, is_404: bool) -> bool {
        self.is_embed() && (singular || is_404)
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

    /// Whether this is a comment feed (`contracts/query/comment-feed.md`).
    ///
    /// A posts page clears the flag unless `withcomments` is PHP-nonempty.
    #[must_use]
    pub fn is_comment_feed(
        &self,
        withoutcomments: Option<&[u8]>,
        singular: bool,
        posts_page: bool,
    ) -> bool {
        if !self.feed_flag {
            return false;
        }
        if posts_page && !php_nonempty(&self.withcomments) {
            return false;
        }
        php_nonempty(&self.withcomments) || (php_empty(withoutcomments.unwrap_or(&[])) && singular)
    }
}

fn rewrite_comments(feed: &[u8], withcomments: Option<&[u8]>) -> (Box<[u8]>, Box<[u8]>) {
    if contains_mark(feed) {
        (strip_mark(feed), Box::from(&b"1"[..]))
    } else {
        (
            Box::from(feed),
            withcomments.map(Box::from).unwrap_or_default(),
        )
    }
}

fn contains_mark(feed: &[u8]) -> bool {
    feed.windows(COMMENTS_MARK.len())
        .any(|window| window == COMMENTS_MARK)
}

fn strip_mark(feed: &[u8]) -> Box<[u8]> {
    let mut out = Vec::with_capacity(feed.len());
    let mut index = 0;
    while index < feed.len() {
        if feed[index..].starts_with(COMMENTS_MARK) {
            index += COMMENTS_MARK.len();
        } else {
            out.push(feed[index]);
            index += 1;
        }
    }
    out.into()
}

fn php_empty(bytes: &[u8]) -> bool {
    bytes.is_empty() || bytes == b"0"
}

fn php_nonempty(bytes: &[u8]) -> bool {
    !php_empty(bytes)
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
        let missing = ViewVar::parse(None, None, None, None, None);
        assert_eq!(missing.feed(), b"");
        assert!(!missing.is_feed());
        assert!(!missing.is_embed());
        assert!(!missing.is_trackback());
        assert!(!missing.is_paged());
        assert_eq!(missing.paged(), 0);
        let empty = ViewVar::parse(Some(b""), Some(b""), Some(b""), Some(b""), None);
        assert!(!empty.is_feed());
        assert!(!empty.is_embed());
        assert!(!empty.is_trackback());
        assert!(!empty.is_paged());
        assert!(!ViewVar::parse(None, None, None, Some(b"1"), None).is_paged());
    }

    #[test]
    fn present_strings_and_pages() {
        let feed = ViewVar::parse(Some(b"rss2"), None, None, None, None);
        assert_eq!(feed.feed(), b"rss2");
        assert!(feed.is_feed());
        assert!(ViewVar::parse(Some(b"0"), None, None, None, None).is_feed());
        let embed = ViewVar::parse(None, Some(b" true "), None, None, None);
        assert_eq!(embed.embed(), b" true ");
        assert!(embed.is_embed());
        assert!(!embed.is_embed_for(false, false));
        assert!(embed.is_embed_for(true, false));
        assert!(embed.is_embed_for(false, true));
        let tb = ViewVar::parse(None, None, Some(b"1"), None, None);
        assert_eq!(tb.trackback(), b"1");
        assert!(tb.is_trackback());
        let paged = ViewVar::parse(None, None, None, Some(b"-3"), None);
        assert_eq!(paged.paged(), 3);
        assert!(paged.is_paged());
        assert_eq!(
            ViewVar::parse(None, None, None, Some(b"2abc"), None).paged(),
            2
        );
    }

    #[test]
    fn comments_prefix_rewrites_feed() {
        let stripped = ViewVar::parse(Some(b"comments-rss2"), None, None, None, None);
        assert_eq!(stripped.feed(), b"rss2");
        assert_eq!(stripped.withcomments(), b"1");
        assert!(stripped.is_feed());
        assert!(stripped.is_comment_feed(None, false, false));
        let only = ViewVar::parse(Some(b"comments-"), None, None, None, None);
        assert_eq!(only.feed(), b"");
        assert!(only.is_feed());
        assert!(only.is_comment_feed(None, false, false));
        let case = ViewVar::parse(Some(b"COMMENTS-rss2"), None, None, None, None);
        assert_eq!(case.feed(), b"COMMENTS-rss2");
        assert!(!case.is_comment_feed(None, false, false));
        let twice = ViewVar::parse(
            Some(b"comments-comments-atom"),
            None,
            None,
            None,
            Some(b"0"),
        );
        assert_eq!(twice.feed(), b"atom");
        assert_eq!(twice.withcomments(), b"1");
        assert!(twice.is_comment_feed(None, false, false));
    }
}
