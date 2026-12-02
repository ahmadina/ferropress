//! Combined archive flag after `parse_query`.

use crate::{AuthorVar, CategoryVar, DateFlags, TagVar, TaxVar, TypeArchive};

/// The archive request after bound flags (`contracts/query/archive.md`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Archive {
    archive: bool,
}

impl Archive {
    /// Combine already-bound date, author, category, tag, taxonomy and
    /// post-type archive flags.
    #[must_use]
    pub fn resolve(
        date: DateFlags,
        author: &AuthorVar,
        category: &CategoryVar,
        tag: &TagVar,
        tax: &TaxVar,
        type_archive: TypeArchive,
    ) -> Self {
        Self {
            archive: date.is_date()
                || author.is_author()
                || category.is_category()
                || tag.is_tag()
                || tax.is_category()
                || tax.is_tag()
                || tax.is_tax()
                || type_archive.is_type_archive(),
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
    use crate::{
        AuthorVar, CategoryVar, DateFlags, DateParts, TagVar, TaxVar, TypeArchive, TypeVar,
    };

    fn empty() -> Archive {
        Archive::resolve(
            DateFlags::resolve(DateParts::parse(None, None, None)),
            &AuthorVar::parse(None, None),
            &CategoryVar::parse(None, None),
            &TagVar::parse(None, None),
            &TaxVar::parse(None, None),
            TypeArchive::none(),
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
                TypeArchive::none(),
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
                TypeArchive::none(),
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
            TypeArchive::none(),
        );
        assert!(date.is_archive());
        let author = Archive::resolve(
            DateFlags::resolve(DateParts::parse(None, None, None)),
            &AuthorVar::parse(Some(b"1"), None),
            &CategoryVar::parse(None, None),
            &TagVar::parse(None, None),
            &TaxVar::parse(None, None),
            TypeArchive::none(),
        );
        assert!(author.is_archive());
        let category = Archive::resolve(
            DateFlags::resolve(DateParts::parse(None, None, None)),
            &AuthorVar::parse(None, None),
            &CategoryVar::parse(Some(b"1"), None),
            &TagVar::parse(None, None),
            &TaxVar::parse(None, None),
            TypeArchive::none(),
        );
        assert!(category.is_archive());
        let tag = Archive::resolve(
            DateFlags::resolve(DateParts::parse(None, None, None)),
            &AuthorVar::parse(None, None),
            &CategoryVar::parse(None, None),
            &TagVar::parse(Some(b"news"), None),
            &TaxVar::parse(None, None),
            TypeArchive::none(),
        );
        assert!(tag.is_archive());
        let tax = Archive::resolve(
            DateFlags::resolve(DateParts::parse(None, None, None)),
            &AuthorVar::parse(None, None),
            &CategoryVar::parse(None, None),
            &TagVar::parse(None, None),
            &TaxVar::parse(Some(b"genre"), Some(b"jazz")),
            TypeArchive::none(),
        );
        assert!(tax.is_archive());
        let type_archive = Archive::resolve(
            DateFlags::resolve(DateParts::parse(None, None, None)),
            &AuthorVar::parse(None, None),
            &CategoryVar::parse(None, None),
            &TagVar::parse(None, None),
            &TaxVar::parse(None, None),
            TypeArchive::resolve(&TypeVar::parse(Some(b"book")), Some(b"1")),
        );
        assert!(type_archive.is_archive());
        assert!(
            !Archive::resolve(
                DateFlags::resolve(DateParts::parse(None, None, None)),
                &AuthorVar::parse(None, None),
                &CategoryVar::parse(None, None),
                &TagVar::parse(None, None),
                &TaxVar::parse(None, None),
                TypeArchive::resolve(&TypeVar::parse_list(&[b"book"]), Some(b"1")),
            )
            .is_archive()
        );
    }
}
