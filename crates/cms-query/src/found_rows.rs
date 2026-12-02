//! The `no_found_rows` query var after `get_posts` fill.

use php_value::PhpString;
use php_value::Value;
use php_value::ops::Collect;

/// Whether to skip counting found rows (`contracts/query/found-rows.md`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FoundRows {
    skip: bool,
}

impl FoundRows {
    /// Parse optional raw bytes the way `get_posts` reads `no_found_rows`.
    ///
    /// A missing key is false. A present key is PHP `(bool)`.
    #[must_use]
    pub fn parse(raw: Option<&[u8]>) -> Self {
        Self {
            skip: raw.is_some_and(php_truthy),
        }
    }

    /// Whether found-rows counting is skipped.
    #[must_use]
    pub const fn is_skipped(self) -> bool {
        self.skip
    }
}

fn php_truthy(bytes: &[u8]) -> bool {
    let value = Value::from(PhpString::from(bytes));
    let mut cx = Collect::default();
    value.to_bool(&mut cx).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::FoundRows;

    #[test]
    fn missing_and_zero() {
        assert!(!FoundRows::parse(None).is_skipped());
        assert!(!FoundRows::parse(Some(b"")).is_skipped());
        assert!(!FoundRows::parse(Some(b"0")).is_skipped());
    }

    #[test]
    fn truthy_skips() {
        assert!(FoundRows::parse(Some(b"1")).is_skipped());
        assert!(FoundRows::parse(Some(b"true")).is_skipped());
        assert!(FoundRows::parse(Some(b"false")).is_skipped());
    }
}
