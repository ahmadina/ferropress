//! The `preview` query var after `parse_query`.

/// The parsed `preview` query var (`contracts/query/preview.md`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PreviewVar {
    value: Box<[u8]>,
}

impl PreviewVar {
    /// Parse optional raw bytes the way `parse_query` reads `preview`.
    ///
    /// Missing bytes are empty. A scalar is stored as-is. Empty after fill
    /// is not a preview; any other bytes, including `0`, are.
    #[must_use]
    pub fn parse(raw: Option<&[u8]>) -> Self {
        Self {
            value: raw.map(Box::from).unwrap_or_default(),
        }
    }

    /// The stored preview bytes.
    #[must_use]
    pub fn as_bytes(&self) -> &[u8] {
        &self.value
    }

    /// Whether this is a preview request (`preview` is not empty).
    #[must_use]
    pub fn is_preview(&self) -> bool {
        !self.value.is_empty()
    }
}

impl AsRef<[u8]> for PreviewVar {
    fn as_ref(&self) -> &[u8] {
        self.as_bytes()
    }
}

#[cfg(test)]
mod tests {
    use super::PreviewVar;

    #[test]
    fn missing_empty_are_not_preview() {
        let missing = PreviewVar::parse(None);
        assert_eq!(missing.as_bytes(), b"");
        assert!(!missing.is_preview());
        let empty = PreviewVar::parse(Some(b""));
        assert_eq!(empty.as_bytes(), b"");
        assert!(!empty.is_preview());
    }

    #[test]
    fn present_is_preview() {
        let zero = PreviewVar::parse(Some(b"0"));
        assert_eq!(zero.as_bytes(), b"0");
        assert!(zero.is_preview());
        let true_bytes = PreviewVar::parse(Some(b" true "));
        assert_eq!(true_bytes.as_ref(), b" true ");
        assert!(true_bytes.is_preview());
    }
}
