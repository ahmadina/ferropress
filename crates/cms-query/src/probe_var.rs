//! The `robots`, `favicon` and `sitemap` query vars after `parse_query`.

/// Which well-known probe won (`contracts/query/probe.md`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Probe {
    /// No robots, favicon, or sitemap claimed the query.
    None,
    /// A nonempty `robots` key.
    Robots,
    /// A nonempty `favicon` key when robots was empty.
    Favicon,
    /// A nonempty `sitemap` key when robots and favicon were empty.
    Sitemap,
}

/// The parsed probe query vars (`contracts/query/probe.md`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProbeVar {
    robots: Box<[u8]>,
    favicon: Box<[u8]>,
    sitemap: Box<[u8]>,
    probe: Probe,
}

impl ProbeVar {
    /// Parse optional raw bytes the way `parse_query` reads the three keys.
    ///
    /// Missing bytes are empty. A scalar is stored as-is. Flags use PHP
    /// `empty`: empty bytes and `0` lose; the first nonempty key wins.
    #[must_use]
    pub fn parse(robots: Option<&[u8]>, favicon: Option<&[u8]>, sitemap: Option<&[u8]>) -> Self {
        let robots = robots.map(Box::from).unwrap_or_default();
        let favicon = favicon.map(Box::from).unwrap_or_default();
        let sitemap = sitemap.map(Box::from).unwrap_or_default();
        let probe = if php_nonempty(&robots) {
            Probe::Robots
        } else if php_nonempty(&favicon) {
            Probe::Favicon
        } else if php_nonempty(&sitemap) {
            Probe::Sitemap
        } else {
            Probe::None
        };
        Self {
            robots,
            favicon,
            sitemap,
            probe,
        }
    }

    /// The stored `robots` bytes.
    #[must_use]
    pub fn robots(&self) -> &[u8] {
        &self.robots
    }

    /// The stored `favicon` bytes.
    #[must_use]
    pub fn favicon(&self) -> &[u8] {
        &self.favicon
    }

    /// The stored `sitemap` bytes.
    #[must_use]
    pub fn sitemap(&self) -> &[u8] {
        &self.sitemap
    }

    /// The winning probe kind.
    #[must_use]
    pub const fn probe(&self) -> Probe {
        self.probe
    }

    /// Whether this is a robots request.
    #[must_use]
    pub const fn is_robots(&self) -> bool {
        matches!(self.probe, Probe::Robots)
    }

    /// Whether this is a favicon request.
    #[must_use]
    pub const fn is_favicon(&self) -> bool {
        matches!(self.probe, Probe::Favicon)
    }

    /// Whether this is a sitemap request.
    #[must_use]
    pub const fn is_sitemap(&self) -> bool {
        matches!(self.probe, Probe::Sitemap)
    }
}

fn php_nonempty(bytes: &[u8]) -> bool {
    !bytes.is_empty() && bytes != b"0"
}

#[cfg(test)]
mod tests {
    use super::{Probe, ProbeVar};

    #[test]
    fn missing_empty_and_zero() {
        let missing = ProbeVar::parse(None, None, None);
        assert_eq!(missing.robots(), b"");
        assert!(!missing.is_robots());
        assert!(!missing.is_favicon());
        assert!(!missing.is_sitemap());
        assert!(matches!(missing.probe(), Probe::None));
        let zeros = ProbeVar::parse(Some(b"0"), Some(b""), Some(b"0"));
        assert!(!zeros.is_robots());
        assert!(!zeros.is_favicon());
        assert!(!zeros.is_sitemap());
    }

    #[test]
    fn first_nonempty_wins() {
        let robots = ProbeVar::parse(Some(b"1"), Some(b"1"), Some(b"1"));
        assert!(robots.is_robots());
        assert!(!robots.is_favicon());
        assert!(!robots.is_sitemap());
        assert_eq!(robots.favicon(), b"1");
        let favicon = ProbeVar::parse(Some(b"0"), Some(b"1"), Some(b"1"));
        assert!(favicon.is_favicon());
        assert!(!favicon.is_robots());
        assert!(!favicon.is_sitemap());
        let sitemap = ProbeVar::parse(None, Some(b""), Some(b"index"));
        assert!(sitemap.is_sitemap());
        assert_eq!(sitemap.sitemap(), b"index");
        assert!(ProbeVar::parse(Some(b"00"), None, None).is_robots());
        assert!(ProbeVar::parse(None, Some(b" "), None).is_favicon());
    }
}
