//! The `menu_order` query var after `parse_query`.

use php_value::PhpString;
use php_value::Value;
use php_value::ops::Collect;

/// The parsed `menu_order` query var (`contracts/query/menu.md`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MenuVar {
    value: Box<[u8]>,
}

impl MenuVar {
    /// Parse optional raw bytes the way `parse_query` reads `menu_order`.
    ///
    /// Missing or empty bytes stay empty. Any other scalar is `absint`.
    #[must_use]
    pub fn parse(raw: Option<&[u8]>) -> Self {
        Self {
            value: raw
                .filter(|bytes| !bytes.is_empty())
                .map(|bytes| absint(bytes).to_string().into_bytes().into())
                .unwrap_or_default(),
        }
    }

    /// A non-scalar `menu_order` stores empty bytes.
    #[must_use]
    pub fn parse_non_scalar() -> Self {
        Self {
            value: Box::default(),
        }
    }

    /// The stored order after `absint`, or empty.
    #[must_use]
    pub fn value(&self) -> Option<i64> {
        if self.value.is_empty() {
            None
        } else {
            Some(php_int(&self.value))
        }
    }

    /// The stored order as decimal bytes, or empty.
    #[must_use]
    pub fn as_bytes(&self) -> &[u8] {
        &self.value
    }
}

impl AsRef<[u8]> for MenuVar {
    fn as_ref(&self) -> &[u8] {
        self.as_bytes()
    }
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
    use super::MenuVar;

    #[test]
    fn missing_and_empty() {
        let missing = MenuVar::parse(None);
        assert_eq!(missing.value(), None);
        assert_eq!(missing.as_bytes(), b"");
        assert_eq!(MenuVar::parse(Some(b"")).value(), None);
    }

    #[test]
    fn nonempty_absint() {
        assert_eq!(MenuVar::parse(Some(b"0")).value(), Some(0));
        assert_eq!(MenuVar::parse(Some(b"0")).as_bytes(), b"0");
        assert_eq!(MenuVar::parse(Some(b"4")).value(), Some(4));
        assert_eq!(MenuVar::parse(Some(b"-3")).value(), Some(3));
        assert_eq!(MenuVar::parse(Some(b" 2abc")).value(), Some(2));
        assert_eq!(MenuVar::parse(Some(b" ")).value(), Some(0));
        assert_eq!(MenuVar::parse(Some(b"5")).as_ref(), b"5");
    }
}
