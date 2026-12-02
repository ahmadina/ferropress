//! The `post_name__in` query var after fill.

/// Parsed post-name list (`contracts/query/post-names.md`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PostNames {
    names: Box<[u8]>,
}

impl PostNames {
    /// Parse `post_name__in` the way `get_posts` stores it before SQL.
    ///
    /// Entries are unique and sorted as supplied bytes. Slug sanitizing
    /// is not applied.
    #[must_use]
    pub fn parse(names: &[&[u8]]) -> Self {
        Self {
            names: join_names(&unique_sorted(names)),
        }
    }

    /// The stored names, comma-separated.
    #[must_use]
    pub fn as_bytes(&self) -> &[u8] {
        &self.names
    }

    /// Whether the list has at least one entry.
    #[must_use]
    pub fn is_in(&self) -> bool {
        !self.names.is_empty()
    }
}

impl AsRef<[u8]> for PostNames {
    fn as_ref(&self) -> &[u8] {
        self.as_bytes()
    }
}

fn unique_sorted(items: &[&[u8]]) -> Vec<Box<[u8]>> {
    if items.is_empty() {
        return Vec::new();
    }
    let mut names: Vec<Box<[u8]>> = items.iter().copied().map(Box::from).collect();
    names.sort_unstable();
    names.dedup();
    names
}

fn join_names(names: &[Box<[u8]>]) -> Box<[u8]> {
    let mut out = Vec::new();
    for (index, name) in names.iter().enumerate() {
        if index > 0 {
            out.push(b',');
        }
        out.extend_from_slice(name);
    }
    out.into()
}

#[cfg(test)]
mod tests {
    use super::PostNames;

    #[test]
    fn empty_and_unique_sort() {
        let empty = PostNames::parse(&[]);
        assert_eq!(empty.as_bytes(), b"");
        assert!(!empty.is_in());
        let parsed = PostNames::parse(&[b"zeta", b"alpha", b"alpha"]);
        assert_eq!(parsed.as_bytes(), b"alpha,zeta");
        assert!(parsed.is_in());
        assert_eq!(parsed.as_ref(), b"alpha,zeta");
    }
}
