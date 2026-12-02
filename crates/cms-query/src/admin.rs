//! Injected admin request mark after `parse_query`.

/// Whether this request is an admin request (`contracts/query/admin.md`).
///
/// The admin screen check is injected. This crate does not inspect the
/// request path.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Admin {
    admin: bool,
}

impl Admin {
    /// A non-admin request.
    #[must_use]
    pub const fn none() -> Self {
        Self { admin: false }
    }

    /// Resolve from an injected admin-request mark.
    #[must_use]
    pub const fn from_request(admin: bool) -> Self {
        Self { admin }
    }

    /// Whether this is an admin request.
    #[must_use]
    pub const fn is_admin(self) -> bool {
        self.admin
    }
}

#[cfg(test)]
mod tests {
    use super::Admin;

    #[test]
    fn injected_mark() {
        assert!(!Admin::none().is_admin());
        assert!(!Admin::from_request(false).is_admin());
        assert!(Admin::from_request(true).is_admin());
    }
}
