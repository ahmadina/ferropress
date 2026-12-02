//! The `post_type` query var after `parse_query`.

/// The parsed `post_type` query var (`contracts/query/type.md`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TypeVar {
    value: Box<[u8]>,
    list: bool,
}

impl TypeVar {
    /// Parse optional scalar bytes the way `parse_query` reads `post_type`.
    ///
    /// PHP-empty values are stored as-is. A nonempty scalar is `sanitize_key`.
    #[must_use]
    pub fn parse(raw: Option<&[u8]>) -> Self {
        let bytes = raw.unwrap_or(&[]);
        Self {
            value: if php_empty(bytes) {
                Box::from(bytes)
            } else {
                sanitize_key(bytes)
            },
            list: false,
        }
    }

    /// Parse a list the way `parse_query` reads an array `post_type`.
    ///
    /// An empty list stores empty. Otherwise each entry is `sanitize_key`,
    /// then unique and sorted. Arrays do not set a type-archive flag.
    #[must_use]
    pub fn parse_list(items: &[&[u8]]) -> Self {
        if items.is_empty() {
            return Self {
                value: Box::default(),
                list: true,
            };
        }
        let mut keys: Vec<Box<[u8]>> = items.iter().copied().map(sanitize_key).collect();
        keys.sort_unstable();
        keys.dedup();
        Self {
            value: join_keys(&keys),
            list: true,
        }
    }

    /// The stored type bytes after sanitizing.
    #[must_use]
    pub fn as_bytes(&self) -> &[u8] {
        &self.value
    }

    /// Whether the caller supplied an array `post_type`.
    #[must_use]
    pub const fn is_list(&self) -> bool {
        self.list
    }
}

impl AsRef<[u8]> for TypeVar {
    fn as_ref(&self) -> &[u8] {
        self.as_bytes()
    }
}

/// Post-type archive flag after `parse_query` (`contracts/query/type-archive.md`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TypeArchive {
    archive: bool,
}

impl TypeArchive {
    /// No type-archive claim.
    #[must_use]
    pub const fn none() -> Self {
        Self { archive: false }
    }

    /// Resolve from a parsed type and injected `has_archive` bytes.
    ///
    /// `has_archive` is `None` when no type object exists. PHP-empty bytes
    /// (including `"0"`) are not an archive. Arrays never set the flag.
    #[must_use]
    pub fn resolve(kind: &TypeVar, has_archive: Option<&[u8]>) -> Self {
        let archive = !kind.list
            && !php_empty(&kind.value)
            && has_archive.is_some_and(|bytes| !php_empty(bytes));
        Self { archive }
    }

    /// Whether this is a post-type archive.
    #[must_use]
    pub const fn is_type_archive(self) -> bool {
        self.archive
    }
}

fn php_empty(bytes: &[u8]) -> bool {
    bytes.is_empty() || bytes == b"0"
}

fn sanitize_key(bytes: &[u8]) -> Box<[u8]> {
    bytes
        .iter()
        .copied()
        .map(|byte| byte.to_ascii_lowercase())
        .filter(|byte| {
            byte.is_ascii_lowercase() || byte.is_ascii_digit() || *byte == b'_' || *byte == b'-'
        })
        .collect()
}

fn join_keys(keys: &[Box<[u8]>]) -> Box<[u8]> {
    let mut out = Vec::new();
    for (index, key) in keys.iter().enumerate() {
        if index > 0 {
            out.push(b',');
        }
        out.extend_from_slice(key);
    }
    out.into()
}

#[cfg(test)]
mod tests {
    use super::{TypeArchive, TypeVar};

    #[test]
    fn missing_empty_and_zero() {
        assert_eq!(TypeVar::parse(None).as_bytes(), b"");
        assert_eq!(TypeVar::parse(Some(b"")).as_bytes(), b"");
        assert_eq!(TypeVar::parse(Some(b"0")).as_bytes(), b"0");
        assert_eq!(TypeVar::parse_list(&[]).as_bytes(), b"");
    }

    #[test]
    fn scalar_and_list() {
        assert_eq!(TypeVar::parse(Some(b"Post")).as_bytes(), b"post");
        assert_eq!(TypeVar::parse(Some(b"post,page")).as_bytes(), b"postpage");
        assert_eq!(TypeVar::parse(Some(b"foo.bar")).as_bytes(), b"foobar");
        assert_eq!(TypeVar::parse(Some(b"00")).as_ref(), b"00");
        let list = TypeVar::parse_list(&[b"Page", b"post", b"page"]);
        assert_eq!(list.as_bytes(), b"page,post");
        assert!(list.is_list());
        assert!(!TypeVar::parse(Some(b"post")).is_list());
    }

    #[test]
    fn type_archive() {
        let book = TypeVar::parse(Some(b"book"));
        assert!(TypeArchive::resolve(&book, Some(b"1")).is_type_archive());
        assert!(TypeArchive::resolve(&book, Some(b"news")).is_type_archive());
        assert!(!TypeArchive::resolve(&book, Some(b"0")).is_type_archive());
        assert!(!TypeArchive::resolve(&book, Some(b"")).is_type_archive());
        assert!(!TypeArchive::resolve(&book, None).is_type_archive());
        assert!(!TypeArchive::resolve(&TypeVar::parse(Some(b"0")), Some(b"1")).is_type_archive());
        assert!(
            !TypeArchive::resolve(&TypeVar::parse_list(&[b"book"]), Some(b"1")).is_type_archive()
        );
        assert!(!TypeArchive::none().is_type_archive());
    }
}
