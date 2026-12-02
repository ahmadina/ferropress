//! The `title` query var after `parse_query`.

/// Bytes PHP `trim` strips from both ends (space, tab, LF, CR, VT, NUL).
const TRIM: &[u8] = b" \t\n\r\x0b\0";

/// The parsed `title` query var (`contracts/query/title.md`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TitleVar {
    value: Box<[u8]>,
}

impl TitleVar {
    /// Parse optional raw bytes the way `parse_query` reads `title`.
    ///
    /// Missing bytes are empty. A scalar is stored after PHP `trim`.
    #[must_use]
    pub fn parse(raw: Option<&[u8]>) -> Self {
        Self {
            value: raw.map_or(&[][..], php_trim).into(),
        }
    }

    /// A non-scalar `title` stores empty bytes.
    #[must_use]
    pub fn parse_non_scalar() -> Self {
        Self {
            value: Box::default(),
        }
    }

    /// The stored title bytes after trim.
    #[must_use]
    pub fn as_bytes(&self) -> &[u8] {
        &self.value
    }
}

impl AsRef<[u8]> for TitleVar {
    fn as_ref(&self) -> &[u8] {
        self.as_bytes()
    }
}

fn php_trim(bytes: &[u8]) -> &[u8] {
    let start = bytes
        .iter()
        .position(|byte| !TRIM.contains(byte))
        .unwrap_or(bytes.len());
    let end = bytes
        .iter()
        .rposition(|byte| !TRIM.contains(byte))
        .map_or(start, |index| index + 1);
    if start >= end {
        &[]
    } else {
        &bytes[start..end]
    }
}

#[cfg(test)]
mod tests {
    use super::TitleVar;

    #[test]
    fn missing_empty_and_whitespace() {
        let missing = TitleVar::parse(None);
        assert_eq!(missing.as_bytes(), b"");
        let empty = TitleVar::parse(Some(b""));
        assert_eq!(empty.as_bytes(), b"");
        let spaces = TitleVar::parse(Some(b" \t\n\r\x0b\0"));
        assert_eq!(spaces.as_bytes(), b"");
    }

    #[test]
    fn trimmed_and_zero() {
        let parsed = TitleVar::parse(Some(b" Hello "));
        assert_eq!(parsed.as_bytes(), b"Hello");
        let zero = TitleVar::parse(Some(b"0"));
        assert_eq!(zero.as_bytes(), b"0");
        assert_eq!(TitleVar::parse(Some(b"a b")).as_bytes(), b"a b");
        assert_eq!(TitleVar::parse(Some(b"x")).as_ref(), b"x");
    }
}
