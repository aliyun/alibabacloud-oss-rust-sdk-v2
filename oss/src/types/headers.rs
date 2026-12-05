//! Case-insensitive, single-value HTTP header map used for public SDK parameters.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

/// One stored header. The original name spelling is kept only when it differs
/// from the lowercase map key.
#[derive(Clone, Debug, PartialEq, Eq)]
struct HeaderEntry {
    /// Original spelling of the header name, `None` when it is already lowercase.
    name: Option<String>,
    value: String,
}

/// A case-insensitive, single-value map of HTTP headers.
///
/// HTTP header names are case-insensitive, so `Content-Type` and `content-type`
/// refer to the same entry. Each name holds a single value: the latest write
/// wins and also sets the wire spelling of the name. The original spelling is
/// preserved so that [`Headers::iter`] can reproduce it, while
/// [`Headers::iter_normalized`] yields lowercase names for signing.
///
/// This is the public parameter type. At the transport boundary it is converted
/// to [`http::HeaderMap`] (which is multi-value and byte-oriented).
///
/// # Examples
///
/// ```
/// use alibabacloud_oss_sdk_rust_v2::Headers;
///
/// let mut headers = Headers::new();
/// headers.insert("Content-Type", "text/plain");
/// assert_eq!(headers.get("content-type"), Some("text/plain"));
/// assert_eq!(headers.get("CONTENT-TYPE"), Some("text/plain"));
///
/// // Last write wins, and sets the wire spelling.
/// headers.insert("content-type", "application/json");
/// assert_eq!(headers.get("Content-Type"), Some("application/json"));
/// assert_eq!(headers.len(), 1);
/// ```
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Headers {
    /// Keyed by lowercase name; the entry stores the original spelling only when
    /// it differs from the key.
    map: HashMap<String, HeaderEntry>,
}

impl Headers {
    /// Creates an empty header map.
    pub fn new() -> Self {
        Self::default()
    }

    /// Inserts a header, replacing any existing value for the same name
    /// (case-insensitive). The latest write also sets the wire spelling.
    /// Returns the previous value if the name was already present.
    ///
    /// An owned name is taken as-is; a name that is already lowercase becomes the
    /// map key without a copy.
    pub fn insert(&mut self, name: impl Into<String>, value: impl Into<String>) -> Option<String> {
        let name = name.into();
        let value = value.into();
        let (key, spelling) = if name.bytes().any(|b| b.is_ascii_uppercase()) {
            (name.to_ascii_lowercase(), Some(name))
        } else {
            (name, None)
        };
        self.map
            .insert(
                key,
                HeaderEntry {
                    name: spelling,
                    value,
                },
            )
            .map(|e| e.value)
    }

    /// Gets a header value by name (case-insensitive).
    pub fn get(&self, name: &str) -> Option<&str> {
        let entry = self
            .map
            .get(name)
            .or_else(|| self.map.get(&name.to_ascii_lowercase()))?;
        Some(entry.value.as_str())
    }

    /// Returns true if a header with the given name exists (case-insensitive).
    pub fn contains_key(&self, name: &str) -> bool {
        self.map.contains_key(name) || self.map.contains_key(&name.to_ascii_lowercase())
    }

    /// Removes a header by name (case-insensitive), returning its value.
    pub fn remove(&mut self, name: &str) -> Option<String> {
        self.map
            .remove(name)
            .or_else(|| self.map.remove(&name.to_ascii_lowercase()))
            .map(|e| e.value)
    }

    /// Returns true if there are no headers.
    pub fn is_empty(&self) -> bool {
        self.map.is_empty()
    }

    /// Returns the number of distinct header names.
    pub fn len(&self) -> usize {
        self.map.len()
    }

    /// Removes all headers.
    pub fn clear(&mut self) {
        self.map.clear();
    }

    /// Iterates over `(name, value)` pairs using the original name spelling.
    /// Order is unspecified.
    pub fn iter(&self) -> impl Iterator<Item = (&str, &str)> + '_ {
        self.map
            .iter()
            .map(|(k, e)| (e.name.as_deref().unwrap_or(k.as_str()), e.value.as_str()))
    }

    /// Iterates over `(lowercase_name, value)` pairs, suitable for signing.
    /// Order is unspecified.
    pub fn iter_normalized(&self) -> impl Iterator<Item = (&str, &str)> + '_ {
        self.map.iter().map(|(k, e)| (k.as_str(), e.value.as_str()))
    }

    /// Builds a `Headers` from an [`http::HeaderMap`].
    ///
    /// Multi-value names collapse to their first value; values that are not
    /// valid UTF-8 are skipped. Name spelling comes from the `HeaderMap`
    /// (already lowercase).
    pub fn from_header_map(map: &http::HeaderMap) -> Self {
        let mut headers = Self {
            map: HashMap::with_capacity(map.len()),
        };
        for (name, value) in map.iter() {
            // Keep the first value for multi-value names.
            if headers.contains_key(name.as_str()) {
                continue;
            }
            if let Ok(v) = value.to_str() {
                headers.insert(name.as_str(), v);
            }
        }
        headers
    }
}

impl<K: Into<String>, V: Into<String>> FromIterator<(K, V)> for Headers {
    fn from_iter<I: IntoIterator<Item = (K, V)>>(iter: I) -> Self {
        let mut headers = Self::new();
        for (name, value) in iter {
            headers.insert(name, value);
        }
        headers
    }
}

impl Serialize for Headers {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeMap;
        let mut map = serializer.serialize_map(Some(self.map.len()))?;
        for (name, value) in self.iter() {
            map.serialize_entry(name, value)?;
        }
        map.end()
    }
}

impl<'de> Deserialize<'de> for Headers {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let map = HashMap::<String, String>::deserialize(deserializer)?;
        Ok(map.into_iter().collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_case_insensitive_get_and_insert() {
        let mut h = Headers::new();
        h.insert("Content-Type", "text/plain");
        assert_eq!(h.get("content-type"), Some("text/plain"));
        assert_eq!(h.get("CONTENT-TYPE"), Some("text/plain"));
        assert_eq!(h.get("Content-Type"), Some("text/plain"));
        assert_eq!(h.get("x-oss-missing"), None);
        assert!(h.contains_key("CONTENT-TYPE"));
        assert!(!h.contains_key("x-oss-missing"));
    }

    #[test]
    fn test_last_write_wins_and_spelling() {
        let mut h = Headers::new();
        h.insert("X-Oss-Meta-Author", "alice");
        let old = h.insert("x-oss-meta-author", "bob");
        assert_eq!(old.as_deref(), Some("alice"));
        assert_eq!(h.len(), 1);
        assert_eq!(h.get("X-OSS-META-AUTHOR"), Some("bob"));
        // Latest write sets the wire spelling.
        let names: Vec<&str> = h.iter().map(|(k, _)| k).collect();
        assert_eq!(names, vec!["x-oss-meta-author"]);
        // Normalized iteration is lowercase.
        let norm: Vec<&str> = h.iter_normalized().map(|(k, _)| k).collect();
        assert_eq!(norm, vec!["x-oss-meta-author"]);
    }

    #[test]
    fn test_original_spelling_preserved() {
        let mut h = Headers::new();
        h.insert("Content-Type", "text/plain");
        let pairs: Vec<(&str, &str)> = h.iter().collect();
        assert_eq!(pairs, vec![("Content-Type", "text/plain")]);
        let norm: Vec<(&str, &str)> = h.iter_normalized().collect();
        assert_eq!(norm, vec![("content-type", "text/plain")]);
    }

    #[test]
    fn test_remove_and_clear() {
        let mut h = Headers::new();
        h.insert("ETag", "abc");
        assert_eq!(h.remove("etag").as_deref(), Some("abc"));
        assert!(h.is_empty());
        h.insert("A", "1");
        h.insert("B", "2");
        assert_eq!(h.len(), 2);
        h.clear();
        assert!(h.is_empty());
    }

    #[test]
    fn test_from_iterator() {
        let h: Headers = [("Content-Type", "text/plain"), ("X-Oss-Acl", "private")]
            .into_iter()
            .collect();
        assert_eq!(h.len(), 2);
        assert_eq!(h.get("content-type"), Some("text/plain"));
        assert_eq!(h.get("x-oss-acl"), Some("private"));
    }

    #[test]
    fn test_lowercase_name_reused_as_key() {
        let mut h = Headers::new();
        h.insert("x-oss-acl", "private");
        // Borrowed and owning iteration agree with the normalized spelling.
        assert_eq!(h.iter().collect::<Vec<_>>(), vec![("x-oss-acl", "private")]);
        assert_eq!(
            h.iter_normalized().collect::<Vec<_>>(),
            vec![("x-oss-acl", "private")]
        );
        // A later mixed-case write replaces the wire spelling.
        h.insert("X-Oss-Acl", "public-read");
        assert_eq!(
            h.iter().collect::<Vec<_>>(),
            vec![("X-Oss-Acl", "public-read")]
        );
        assert_eq!(
            h.iter_normalized().collect::<Vec<_>>(),
            vec![("x-oss-acl", "public-read")]
        );
        assert_eq!(h.len(), 1);
    }

    #[test]
    fn test_from_header_map_single_value() {
        let mut m = http::HeaderMap::new();
        m.insert("x-oss-request-id", http::HeaderValue::from_static("req-id"));
        m.insert("etag", http::HeaderValue::from_static("\"abc\""));
        let h = Headers::from_header_map(&m);
        assert_eq!(h.get("X-Oss-Request-Id"), Some("req-id"));
        assert_eq!(h.get("ETag"), Some("\"abc\""));
        assert_eq!(h.len(), 2);
    }

    #[test]
    fn test_from_header_map_multi_value_keeps_first() {
        let mut m = http::HeaderMap::new();
        m.append("set-cookie", http::HeaderValue::from_static("a=1"));
        m.append("set-cookie", http::HeaderValue::from_static("b=2"));
        let h = Headers::from_header_map(&m);
        assert_eq!(h.len(), 1);
        assert_eq!(h.get("set-cookie"), Some("a=1"));
    }

    #[test]
    fn test_from_header_map_skips_non_utf8() {
        let mut m = http::HeaderMap::new();
        // obs-text byte 0xff is a valid header value but not valid UTF-8.
        m.insert("x-oss-bin", http::HeaderValue::from_bytes(&[0xff]).unwrap());
        m.insert("x-oss-ok", http::HeaderValue::from_static("ok"));
        let h = Headers::from_header_map(&m);
        assert_eq!(h.get("x-oss-bin"), None);
        assert_eq!(h.get("x-oss-ok"), Some("ok"));
        assert_eq!(h.len(), 1);
    }

    #[test]
    fn test_serde_round_trip() {
        let mut h = Headers::new();
        h.insert("Content-Type", "text/plain");
        h.insert("X-Oss-Meta-Author", "alice");
        let json = serde_json::to_string(&h).unwrap();
        let back: Headers = serde_json::from_str(&json).unwrap();
        assert_eq!(h, back);
        assert_eq!(back.get("content-type"), Some("text/plain"));
        assert_eq!(back.get("x-oss-meta-author"), Some("alice"));
    }
}
