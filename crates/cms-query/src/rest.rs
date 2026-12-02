//! Injected REST main-query mark after `parse_query`.

/// Whether a REST request is serving the main query (`contracts/query/rest.md`).
///
/// Serving and main-query marks are injected. This crate does not inspect
/// the request path.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RestMain {
    block: bool,
}

impl RestMain {
    /// A non-REST request, or a REST request that is not the main query.
    #[must_use]
    pub const fn none() -> Self {
        Self { block: false }
    }

    /// Resolve from injected REST-serving and main-query marks.
    ///
    /// Home is blocked only when both marks are true.
    #[must_use]
    pub const fn from_request(serving: bool, main: bool) -> Self {
        Self {
            block: serving && main,
        }
    }

    /// Whether this REST main query suppresses home.
    #[must_use]
    pub const fn blocks_home(self) -> bool {
        self.block
    }
}

#[cfg(test)]
mod tests {
    use super::RestMain;

    #[test]
    fn both_marks_block() {
        assert!(!RestMain::none().blocks_home());
        assert!(!RestMain::from_request(false, false).blocks_home());
        assert!(!RestMain::from_request(true, false).blocks_home());
        assert!(!RestMain::from_request(false, true).blocks_home());
        assert!(RestMain::from_request(true, true).blocks_home());
    }
}
