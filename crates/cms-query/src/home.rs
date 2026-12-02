//! Combined home flag after `parse_query`.

use crate::{Admin, Archive, ProbeVar, RestMain, SearchVar, Singular, ViewVar};

/// The blog-index request after bound flags (`contracts/query/home.md`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Home {
    home: bool,
}

impl Home {
    /// Combine already-bound singular, archive, search, view, probe,
    /// injected admin and injected REST-main flags.
    ///
    /// 404 is treated as unset. Paged, preview and embed do not suppress
    /// home.
    #[must_use]
    pub fn resolve(
        singular: Singular,
        archive: Archive,
        search: &SearchVar,
        view: &ViewVar,
        probe: &ProbeVar,
        admin: Admin,
        rest: RestMain,
    ) -> Self {
        let blocked = singular.is_singular()
            || archive.is_archive()
            || search.is_search()
            || view.is_feed()
            || view.is_trackback()
            || probe.is_robots()
            || probe.is_favicon()
            || probe.is_sitemap()
            || admin.is_admin()
            || rest.blocks_home();
        Self { home: !blocked }
    }

    /// Whether this is the blog index (`is_home`).
    #[must_use]
    pub const fn is_home(self) -> bool {
        self.home
    }
}

#[cfg(test)]
mod tests {
    use super::Home;
    use crate::{
        Admin, Archive, AuthorVar, CategoryVar, DateFlags, DateParts, ProbeVar, RestMain,
        SearchVar, Singular, TagVar, TaxVar, TypeArchive, ViewVar,
    };

    fn empty_archive() -> Archive {
        Archive::resolve(
            DateFlags::resolve(DateParts::parse(None, None, None)),
            &AuthorVar::parse(None, None),
            &CategoryVar::parse(None, None),
            &TagVar::parse(None, None),
            &TaxVar::parse(None, None),
            TypeArchive::none(),
        )
    }

    fn empty_home() -> Home {
        Home::resolve(
            Singular::None,
            empty_archive(),
            &SearchVar::parse(None),
            &ViewVar::parse(None, None, None, None, None),
            &ProbeVar::parse(None, None, None),
            Admin::none(),
            RestMain::none(),
        )
    }

    #[test]
    fn empty_is_home() {
        assert!(empty_home().is_home());
        assert!(
            Home::resolve(
                Singular::None,
                empty_archive(),
                &SearchVar::parse(None),
                &ViewVar::parse(None, None, None, Some(b"2"), None),
                &ProbeVar::parse(None, None, None),
                Admin::none(),
                RestMain::none(),
            )
            .is_home()
        );
    }

    #[test]
    fn bound_flags_block_home() {
        assert!(
            !Home::resolve(
                Singular::Single,
                empty_archive(),
                &SearchVar::parse(None),
                &ViewVar::parse(None, None, None, None, None),
                &ProbeVar::parse(None, None, None),
                Admin::none(),
                RestMain::none(),
            )
            .is_home()
        );
        let date = Archive::resolve(
            DateFlags::resolve(DateParts::parse(Some(b"2026"), None, None)),
            &AuthorVar::parse(None, None),
            &CategoryVar::parse(None, None),
            &TagVar::parse(None, None),
            &TaxVar::parse(None, None),
            TypeArchive::none(),
        );
        assert!(
            !Home::resolve(
                Singular::None,
                date,
                &SearchVar::parse(None),
                &ViewVar::parse(None, None, None, None, None),
                &ProbeVar::parse(None, None, None),
                Admin::none(),
                RestMain::none(),
            )
            .is_home()
        );
        assert!(
            !Home::resolve(
                Singular::None,
                empty_archive(),
                &SearchVar::parse(Some(b"")),
                &ViewVar::parse(None, None, None, None, None),
                &ProbeVar::parse(None, None, None),
                Admin::none(),
                RestMain::none(),
            )
            .is_home()
        );
        assert!(
            !Home::resolve(
                Singular::None,
                empty_archive(),
                &SearchVar::parse(None),
                &ViewVar::parse(Some(b"rss2"), None, None, None, None),
                &ProbeVar::parse(None, None, None),
                Admin::none(),
                RestMain::none(),
            )
            .is_home()
        );
        assert!(
            !Home::resolve(
                Singular::None,
                empty_archive(),
                &SearchVar::parse(None),
                &ViewVar::parse(None, None, Some(b"1"), None, None),
                &ProbeVar::parse(None, None, None),
                Admin::none(),
                RestMain::none(),
            )
            .is_home()
        );
        assert!(
            !Home::resolve(
                Singular::None,
                empty_archive(),
                &SearchVar::parse(None),
                &ViewVar::parse(None, None, None, None, None),
                &ProbeVar::parse(Some(b"1"), None, None),
                Admin::none(),
                RestMain::none(),
            )
            .is_home()
        );
    }
}
