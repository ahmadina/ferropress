//! The `post_status` query var after `parse_query`.

/// The parsed `post_status` query var (`contracts/query/status.md`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StatusVar {
    value: Box<[u8]>,
}

impl StatusVar {
    /// Parse optional scalar bytes the way `parse_query` reads `post_status`.
    ///
    /// PHP-empty values are stored as-is. A nonempty scalar keeps `a-z`,
    /// digits, underscore, comma and minus.
    #[must_use]
    pub fn parse(raw: Option<&[u8]>) -> Self {
        let bytes = raw.unwrap_or(&[]);
        Self {
            value: if php_empty(bytes) {
                Box::from(bytes)
            } else {
                keep_status(bytes)
            },
        }
    }

    /// Parse a list the way `parse_query` reads an array `post_status`.
    ///
    /// An empty list stores empty. Otherwise each entry is `sanitize_key`,
    /// then unique and sorted.
    #[must_use]
    pub fn parse_list(items: &[&[u8]]) -> Self {
        if items.is_empty() {
            return Self {
                value: Box::default(),
            };
        }
        let mut keys: Vec<Box<[u8]>> = items.iter().copied().map(sanitize_key).collect();
        keys.sort_unstable();
        keys.dedup();
        Self {
            value: join_keys(&keys),
        }
    }

    /// The stored status bytes after sanitizing.
    #[must_use]
    pub fn as_bytes(&self) -> &[u8] {
        &self.value
    }
}

impl AsRef<[u8]> for StatusVar {
    fn as_ref(&self) -> &[u8] {
        self.as_bytes()
    }
}

fn php_empty(bytes: &[u8]) -> bool {
    bytes.is_empty() || bytes == b"0"
}

fn keep_status(bytes: &[u8]) -> Box<[u8]> {
    bytes
        .iter()
        .copied()
        .filter(|byte| {
            byte.is_ascii_lowercase()
                || byte.is_ascii_digit()
                || *byte == b'_'
                || *byte == b','
                || *byte == b'-'
        })
        .collect()
}

fn sanitize_key(bytes: &[u8]) -> Box<[u8]> {
    bytes
        .iter()
        .copied()
        .map(|byte| byte.to_ascii_lowercase())
        .filter(|byte| {
            byte.is_ascii_lowercase() || byte.is_ascii_digit() || *byte == b'_' || *byte == b'-'
        })
        .collect()
}

fn join_keys(keys: &[Box<[u8]>]) -> Box<[u8]> {
    let mut out = Vec::new();
    for (index, key) in keys.iter().enumerate() {
        if index > 0 {
            out.push(b',');
        }
        out.extend_from_slice(key);
    }
    out.into()
}

#[cfg(test)]
mod tests {
    use super::StatusVar;

    #[test]
    fn missing_empty_and_zero() {
        assert_eq!(StatusVar::parse(None).as_bytes(), b"");
        assert_eq!(StatusVar::parse(Some(b"")).as_bytes(), b"");
        assert_eq!(StatusVar::parse(Some(b"0")).as_bytes(), b"0");
        assert_eq!(StatusVar::parse_list(&[]).as_bytes(), b"");
    }

    #[test]
    fn scalar_and_list() {
        assert_eq!(StatusVar::parse(Some(b"publish")).as_bytes(), b"publish");
        assert_eq!(StatusVar::parse(Some(b"Publish")).as_bytes(), b"ublish");
        assert_eq!(
            StatusVar::parse(Some(b"publish, draft")).as_bytes(),
            b"publish,draft"
        );
        assert_eq!(StatusVar::parse(Some(b"00")).as_ref(), b"00");
        let list = StatusVar::parse_list(&[b"Draft", b"publish", b"draft"]);
        assert_eq!(list.as_bytes(), b"draft,publish");
        assert_eq!(StatusVar::parse_list(&[b"!!!"]).as_bytes(), b"");
    }
}
