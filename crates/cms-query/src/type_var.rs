//! The `post_type` query var after `parse_query`.

/// The parsed `post_type` query var (`contracts/query/type.md`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TypeVar {
    value: Box<[u8]>,
}

impl TypeVar {
    /// Parse optional scalar bytes the way `parse_query` reads `post_type`.
    ///
    /// PHP-empty values are stored as-is. A nonempty scalar is `sanitize_key`.
    /// This does not set a post-type archive flag.
    #[must_use]
    pub fn parse(raw: Option<&[u8]>) -> Self {
        let bytes = raw.unwrap_or(&[]);
        Self {
            value: if php_empty(bytes) {
                Box::from(bytes)
            } else {
                sanitize_key(bytes)
            },
        }
    }

    /// Parse a list the way `parse_query` reads an array `post_type`.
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

    /// The stored type bytes after sanitizing.
    #[must_use]
    pub fn as_bytes(&self) -> &[u8] {
        &self.value
    }
}

impl AsRef<[u8]> for TypeVar {
    fn as_ref(&self) -> &[u8] {
        self.as_bytes()
    }
}

fn php_empty(bytes: &[u8]) -> bool {
    bytes.is_empty() || bytes == b"0"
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
    use super::TypeVar;

    #[test]
    fn missing_empty_and_zero() {
        assert_eq!(TypeVar::parse(None).as_bytes(), b"");
        assert_eq!(TypeVar::parse(Some(b"")).as_bytes(), b"");
        assert_eq!(TypeVar::parse(Some(b"0")).as_bytes(), b"0");
        assert_eq!(TypeVar::parse_list(&[]).as_bytes(), b"");
    }

    #[test]
    fn scalar_and_list() {
        assert_eq!(TypeVar::parse(Some(b"Post")).as_bytes(), b"post");
        assert_eq!(TypeVar::parse(Some(b"post,page")).as_bytes(), b"postpage");
        assert_eq!(TypeVar::parse(Some(b"foo.bar")).as_bytes(), b"foobar");
        assert_eq!(TypeVar::parse(Some(b"00")).as_ref(), b"00");
        let list = TypeVar::parse_list(&[b"Page", b"post", b"page"]);
        assert_eq!(list.as_bytes(), b"page,post");
    }
}
