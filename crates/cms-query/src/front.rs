//! Front-page and posts-page corrections after `parse_query`.

use php_value::PhpString;
use php_value::Value;
use php_value::ops::Collect;
use php_value::ops::loose_equals;

use crate::{Home, PageVar};

const PAGE: u8 = 1;
const HOME: u8 = 1 << 1;
const POSTS: u8 = 1 << 2;
const FRONT: u8 = 1 << 3;

/// Injected reading-settings bytes (`contracts/query/front.md`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FrontOptions<'a> {
    show_on_front: &'a [u8],
    page_on_front: &'a [u8],
    page_for_posts: &'a [u8],
}

impl<'a> FrontOptions<'a> {
    /// Missing options (empty bytes).
    #[must_use]
    pub const fn new() -> Self {
        Self {
            show_on_front: &[],
            page_on_front: &[],
            page_for_posts: &[],
        }
    }

    /// The `show_on_front` option bytes.
    #[must_use]
    pub const fn show_on_front(mut self, bytes: &'a [u8]) -> Self {
        self.show_on_front = bytes;
        self
    }

    /// The `page_on_front` option bytes.
    #[must_use]
    pub const fn page_on_front(mut self, bytes: &'a [u8]) -> Self {
        self.page_on_front = bytes;
        self
    }

    /// The `page_for_posts` option bytes.
    #[must_use]
    pub const fn page_for_posts(mut self, bytes: &'a [u8]) -> Self {
        self.page_for_posts = bytes;
        self
    }
}

/// Home, page and posts-page flags after reading-settings corrections.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Front {
    flags: u8,
    page_id: i64,
}

impl Front {
    /// Correct bound home and `page_id` from injected option bytes.
    ///
    /// `keys` are the original query keys after dropping empty `pagename` and
    /// `embed`. Allowed front-page keys are `preview`, `page`, `paged` and
    /// `cpage`.
    #[must_use]
    pub fn resolve(home: Home, page: PageVar, options: FrontOptions<'_>, keys: &[&[u8]]) -> Self {
        let mut is_page = page.is_page();
        let mut is_home = home.is_home();
        let mut posts_page = false;
        let mut page_id = page.value();
        if is_home
            && options.show_on_front == b"page"
            && !options.page_on_front.is_empty()
            && front_keys(keys)
        {
            is_page = true;
            is_home = false;
            page_id = absint(options.page_on_front);
        }
        if page_id != 0
            && options.show_on_front == b"page"
            && loosely_id(page_id, options.page_for_posts)
        {
            is_page = false;
            is_home = true;
            posts_page = true;
        }
        let front_page = (options.show_on_front == b"posts" && is_home)
            || (options.show_on_front == b"page"
                && !options.page_on_front.is_empty()
                && is_page
                && loosely_id(page_id, options.page_on_front));
        let mut flags = 0;
        if is_page {
            flags |= PAGE;
        }
        if is_home {
            flags |= HOME;
        }
        if posts_page {
            flags |= POSTS;
        }
        if front_page {
            flags |= FRONT;
        }
        Self { flags, page_id }
    }

    /// Whether this is a page request after corrections.
    #[must_use]
    pub const fn is_page(self) -> bool {
        self.flags & PAGE != 0
    }

    /// Whether this is the blog index after corrections.
    #[must_use]
    pub const fn is_home(self) -> bool {
        self.flags & HOME != 0
    }

    /// Whether this is the posts page.
    #[must_use]
    pub const fn is_posts_page(self) -> bool {
        self.flags & POSTS != 0
    }

    /// Whether this is the site front page.
    #[must_use]
    pub const fn is_front_page(self) -> bool {
        self.flags & FRONT != 0
    }

    /// The stored `page_id` after corrections.
    #[must_use]
    pub const fn page_id(self) -> i64 {
        self.page_id
    }
}

fn front_keys(keys: &[&[u8]]) -> bool {
    keys.iter()
        .all(|key| *key == b"preview" || *key == b"page" || *key == b"paged" || *key == b"cpage")
}

fn loosely_id(id: i64, bytes: &[u8]) -> bool {
    let left = Value::from(id);
    let right = Value::from(PhpString::from(bytes));
    let cx = Collect::default();
    loose_equals(&left, &right, &cx).unwrap_or(false)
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
    use super::{Front, FrontOptions};
    use crate::{
        Archive, AuthorVar, CategoryVar, DateFlags, DateParts, Home, PageVar, ProbeVar, SearchVar,
        Singular, TagVar, TaxVar, TypeArchive, ViewVar,
    };

    fn home(singular: Singular) -> Home {
        Home::resolve(
            singular,
            Archive::resolve(
                DateFlags::resolve(DateParts::parse(None, None, None)),
                &AuthorVar::parse(None, None),
                &CategoryVar::parse(None, None),
                &TagVar::parse(None, None),
                &TaxVar::parse(None, None),
                TypeArchive::none(),
            ),
            &SearchVar::parse(None),
            &ViewVar::parse(None, None, None, None, None),
            &ProbeVar::parse(None, None, None),
            crate::Admin::none(),
            crate::RestMain::none(),
        )
    }

    fn empty_home() -> Home {
        home(Singular::None)
    }

    #[test]
    fn posts_and_static() {
        let posts = Front::resolve(
            empty_home(),
            PageVar::parse(None),
            FrontOptions::new().show_on_front(b"posts"),
            &[],
        );
        assert!(posts.is_home());
        assert!(posts.is_front_page());
        assert!(!posts.is_page());
        assert!(!posts.is_posts_page());
        let static_page = Front::resolve(
            empty_home(),
            PageVar::parse(None),
            FrontOptions::new()
                .show_on_front(b"page")
                .page_on_front(b"4"),
            &[],
        );
        assert!(static_page.is_page());
        assert!(!static_page.is_home());
        assert!(static_page.is_front_page());
        assert_eq!(static_page.page_id(), 4);
        let extra = Front::resolve(
            empty_home(),
            PageVar::parse(None),
            FrontOptions::new()
                .show_on_front(b"page")
                .page_on_front(b"4"),
            &[b"s"],
        );
        assert!(extra.is_home());
        assert!(!extra.is_page());
        assert!(!extra.is_front_page());
        let allowed = Front::resolve(
            empty_home(),
            PageVar::parse(None),
            FrontOptions::new()
                .show_on_front(b"page")
                .page_on_front(b"4"),
            &[b"preview", b"paged"],
        );
        assert!(allowed.is_front_page());
        let posts_page = Front::resolve(
            home(Singular::Page),
            PageVar::parse(Some(b"7")),
            FrontOptions::new()
                .show_on_front(b"page")
                .page_on_front(b"4")
                .page_for_posts(b"7"),
            &[b"page_id"],
        );
        assert!(posts_page.is_posts_page());
        assert!(posts_page.is_home());
        assert!(!posts_page.is_page());
        assert!(!posts_page.is_front_page());
    }
}
