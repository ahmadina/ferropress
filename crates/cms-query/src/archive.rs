//! Combined archive flag after `parse_query`.

use crate::{AuthorVar, CategoryVar, DateFlags, TagVar, TaxVar};

/// The archive request after bound flags (`contracts/query/archive.md`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Archive {
    archive: bool,
}

impl Archive {
    /// Combine already-bound date, author, category, tag and taxonomy flags.
    ///
    /// Post-type archives are treated as unset.
    #[must_use]
    pub fn resolve(
        date: DateFlags,
        author: &AuthorVar,
        category: &CategoryVar,
        tag: &TagVar,
        tax: &TaxVar,
    ) -> Self {
        Self {
            archive: date.is_date()
                || author.is_author()
                || category.is_category()
                || tag.is_tag()
                || tax.is_category()
                || tax.is_tag()
                || tax.is_tax(),
        }
    }

    /// Whether this is an archive request (`is_archive`).
    #[must_use]
    pub const fn is_archive(self) -> bool {
        self.archive
    }
}

#[cfg(test)]
mod tests {
    use super::Archive;
    use crate::{AuthorVar, CategoryVar, DateFlags, DateParts, TagVar, TaxVar};

    fn empty() -> Archive {
        Archive::resolve(
            DateFlags::resolve(DateParts::parse(None, None, None)),
            &AuthorVar::parse(None, None),
            &CategoryVar::parse(None, None),
            &TagVar::parse(None, None),
            &TaxVar::parse(None, None),
        )
    }

    #[test]
    fn none_is_not_archive() {
        assert!(!empty().is_archive());
        assert!(
            !Archive::resolve(
                DateFlags::resolve(DateParts::parse(None, None, None)),
                &AuthorVar::parse(Some(b"0"), None),
                &CategoryVar::parse(Some(b"-1"), None),
                &TagVar::parse(None, Some(b"0")),
                &TaxVar::parse(Some(b"genre"), Some(b"0")),
            )
            .is_archive()
        );
        assert!(
            !Archive::resolve(
                DateFlags::resolve(DateParts::parse(None, Some(b"13"), None)),
                &AuthorVar::parse(None, None),
                &CategoryVar::parse(None, None),
                &TagVar::parse(None, None),
                &TaxVar::parse(None, None),
            )
            .is_archive()
        );
    }

    #[test]
    fn each_bound_flag() {
        let date = Archive::resolve(
            DateFlags::resolve(DateParts::parse(Some(b"2026"), None, None)),
            &AuthorVar::parse(None, None),
            &CategoryVar::parse(None, None),
            &TagVar::parse(None, None),
            &TaxVar::parse(None, None),
        );
        assert!(date.is_archive());
        let author = Archive::resolve(
            DateFlags::resolve(DateParts::parse(None, None, None)),
            &AuthorVar::parse(Some(b"1"), None),
            &CategoryVar::parse(None, None),
            &TagVar::parse(None, None),
            &TaxVar::parse(None, None),
        );
        assert!(author.is_archive());
        let category = Archive::resolve(
            DateFlags::resolve(DateParts::parse(None, None, None)),
            &AuthorVar::parse(None, None),
            &CategoryVar::parse(Some(b"1"), None),
            &TagVar::parse(None, None),
            &TaxVar::parse(None, None),
        );
        assert!(category.is_archive());
        let tag = Archive::resolve(
            DateFlags::resolve(DateParts::parse(None, None, None)),
            &AuthorVar::parse(None, None),
            &CategoryVar::parse(None, None),
            &TagVar::parse(Some(b"news"), None),
            &TaxVar::parse(None, None),
        );
        assert!(tag.is_archive());
        let tax = Archive::resolve(
            DateFlags::resolve(DateParts::parse(None, None, None)),
            &AuthorVar::parse(None, None),
            &CategoryVar::parse(None, None),
            &TagVar::parse(None, None),
            &TaxVar::parse(Some(b"genre"), Some(b"jazz")),
        );
        assert!(tax.is_archive());
    }
}
