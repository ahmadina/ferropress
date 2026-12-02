//! The `error` query var and combined 404 flag after `parse_query`.

use php_value::PhpString;
use php_value::Value;
use php_value::ops::Collect;
use php_value::ops::loose_equals;

use crate::{DateFlags, PostVar};

/// The parsed `error` query var (`contracts/query/not-found.md`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ErrorVar {
    value: Box<[u8]>,
}

impl ErrorVar {
    /// Parse optional raw bytes the way `parse_query` reads `error`.
    ///
    /// Missing bytes are empty. A scalar is stored as-is.
    #[must_use]
    pub fn parse(raw: Option<&[u8]>) -> Self {
        Self {
            value: raw.map(Box::from).unwrap_or_default(),
        }
    }

    /// The stored `error` bytes.
    #[must_use]
    pub fn as_bytes(&self) -> &[u8] {
        &self.value
    }

    /// Whether this key loosely equals `404`.
    #[must_use]
    pub fn matches_not_found(&self) -> bool {
        loosely_404(&self.value)
    }
}

/// Combined 404 after `error`, `p` and date parse (`contracts/query/not-found.md`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NotFound {
    not_found: bool,
}

impl NotFound {
    /// Combine already-bound 404 marks.
    ///
    /// `set_404` clearing of other flags is not applied here.
    #[must_use]
    pub fn resolve(error: &ErrorVar, post: PostVar, date: DateFlags) -> Self {
        Self {
            not_found: error.matches_not_found() || post.is_not_found() || date.is_not_found(),
        }
    }

    /// Whether this is a 404 request (`is_404`).
    #[must_use]
    pub const fn is_404(self) -> bool {
        self.not_found
    }
}

fn loosely_404(bytes: &[u8]) -> bool {
    let four = Value::from("404");
    let value = Value::from(PhpString::from(bytes));
    let cx = Collect::default();
    loose_equals(&four, &value, &cx).unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::{ErrorVar, NotFound};
    use crate::{DateFlags, DateParts, PostVar};

    #[test]
    fn error_key() {
        let missing = ErrorVar::parse(None);
        assert_eq!(missing.as_bytes(), b"");
        assert!(!missing.matches_not_found());
        assert!(!ErrorVar::parse(Some(b"0")).matches_not_found());
        assert!(ErrorVar::parse(Some(b"404")).matches_not_found());
        assert!(ErrorVar::parse(Some(b"0404")).matches_not_found());
        assert!(!ErrorVar::parse(Some(b"404abc")).matches_not_found());
    }

    #[test]
    fn combined() {
        let empty_date = DateFlags::resolve(DateParts::parse(None, None, None));
        assert!(
            !NotFound::resolve(&ErrorVar::parse(None), PostVar::parse(None), empty_date).is_404()
        );
        assert!(
            NotFound::resolve(
                &ErrorVar::parse(Some(b"404")),
                PostVar::parse(None),
                empty_date
            )
            .is_404()
        );
        assert!(
            NotFound::resolve(
                &ErrorVar::parse(None),
                PostVar::parse(Some(b"-1")),
                empty_date
            )
            .is_404()
        );
        assert!(
            NotFound::resolve(
                &ErrorVar::parse(None),
                PostVar::parse(None),
                DateFlags::resolve(DateParts::parse(None, Some(b"13"), None)),
            )
            .is_404()
        );
    }
}
