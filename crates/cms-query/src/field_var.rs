//! The `fields` query var after `get_posts` fill.

/// The parsed `fields` query var (`contracts/query/fields.md`).
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum FieldVar {
    /// Only the post id (`ids`).
    Id,
    /// Post id and parent (`id=>parent`).
    IdParent,
    /// The full row (`all`, empty, or any other value).
    Row(Box<[u8]>),
}

impl FieldVar {
    /// Parse optional raw bytes the way `get_posts` reads `fields`.
    ///
    /// Empty bytes become `all` and a full row. Exact `ids` and
    /// `id=>parent` select those columns. Anything else is stored as-is
    /// and still a full row.
    #[must_use]
    pub fn parse(raw: Option<&[u8]>) -> Self {
        match raw.unwrap_or(&[]) {
            b"ids" => Self::Id,
            b"id=>parent" => Self::IdParent,
            b"" => Self::Row(Box::from(&b"all"[..])),
            other => Self::Row(Box::from(other)),
        }
    }

    /// The stored `fields` bytes after empty becomes `all`.
    #[must_use]
    pub fn as_bytes(&self) -> &[u8] {
        match self {
            Self::Id => b"ids",
            Self::IdParent => b"id=>parent",
            Self::Row(bytes) => bytes,
        }
    }

    /// Whether SELECT is the post id only.
    #[must_use]
    pub const fn is_id(&self) -> bool {
        matches!(self, Self::Id)
    }

    /// Whether SELECT is id and parent.
    #[must_use]
    pub const fn is_id_parent(&self) -> bool {
        matches!(self, Self::IdParent)
    }

    /// Whether SELECT is the full row.
    #[must_use]
    pub const fn is_row(&self) -> bool {
        matches!(self, Self::Row(_))
    }
}

impl AsRef<[u8]> for FieldVar {
    fn as_ref(&self) -> &[u8] {
        self.as_bytes()
    }
}

#[cfg(test)]
mod tests {
    use super::FieldVar;

    #[test]
    fn empty_is_all_row() {
        let missing = FieldVar::parse(None);
        assert!(missing.is_row());
        assert_eq!(missing.as_bytes(), b"all");
        let empty = FieldVar::parse(Some(b""));
        assert!(empty.is_row());
        assert_eq!(empty.as_bytes(), b"all");
    }

    #[test]
    fn ids_and_parent() {
        let ids = FieldVar::parse(Some(b"ids"));
        assert!(ids.is_id());
        assert!(!ids.is_id_parent());
        assert!(!ids.is_row());
        assert_eq!(ids.as_bytes(), b"ids");
        let parent = FieldVar::parse(Some(b"id=>parent"));
        assert!(parent.is_id_parent());
        assert!(!parent.is_id());
        assert_eq!(parent.as_bytes(), b"id=>parent");
        assert_eq!(parent.as_ref(), b"id=>parent");
    }

    #[test]
    fn unknown_stays_a_row() {
        let other = FieldVar::parse(Some(b"IDS"));
        assert!(other.is_row());
        assert_eq!(other.as_bytes(), b"IDS");
        assert_eq!(FieldVar::parse(Some(b"all")).as_bytes(), b"all");
    }
}
