//! Case-insensitive, single-value HTTP header map used for public SDK parameters.

use std::collections::HashMap;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::utils::parse_http_date;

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

    /// Gets a header value parsed as `i64` (case-insensitive), returning
    /// `default` when the header is absent or malformed.
    pub fn as_i64_or(&self, name: &str, default: i64) -> i64 {
        self.get(name)
            .and_then(|v| v.parse().ok())
            .unwrap_or(default)
    }

    /// Gets a header value parsed as `i32` (case-insensitive), returning
    /// `default` when the header is absent or malformed.
    pub fn as_i32_or(&self, name: &str, default: i32) -> i32 {
        self.get(name)
            .and_then(|v| v.parse().ok())
            .unwrap_or(default)
    }

    /// Gets a header value parsed as `bool` (case-insensitive), returning
    /// `default` when the header is absent or malformed.
    pub fn as_bool_or(&self, name: &str, default: bool) -> bool {
        self.get(name)
            .and_then(|v| v.parse().ok())
            .unwrap_or(default)
    }

    /// Gets a header value parsed as an HTTP-date (case-insensitive), returning
    /// `None` when the header is absent or malformed.
    ///
    /// ```
    /// # use alibabacloud_oss_sdk_rust_v2::Headers;
    /// let mut headers = Headers::new();
    /// headers.insert("Last-Modified", "Fri, 13 Nov 2015 14:47:53 GMT");
    /// let time = headers.as_http_date("last-modified").unwrap();
    /// assert_eq!(time.to_rfc3339(), "2015-11-13T14:47:53+00:00");
    /// assert_eq!(headers.as_http_date("Expires"), None);
    /// ```
    pub fn as_http_date(&self, name: &str) -> Option<DateTime<Utc>> {
        self.get(name).and_then(parse_http_date)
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

/// Owning iterator over `(name, value)` pairs, with the original name spelling.
/// Produced by [`Headers::into_iter`]. Order is unspecified.
pub struct HeadersIntoIter {
    inner: std::collections::hash_map::IntoIter<String, HeaderEntry>,
}

impl Iterator for HeadersIntoIter {
    type Item = (String, String);

    fn next(&mut self) -> Option<Self::Item> {
        self.inner
            .next()
            .map(|(k, e)| (e.name.unwrap_or(k), e.value))
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        self.inner.size_hint()
    }
}

/// Consumes the map, yielding owned `(name, value)` pairs.
impl IntoIterator for Headers {
    type Item = (String, String);
    type IntoIter = HeadersIntoIter;

    fn into_iter(self) -> Self::IntoIter {
        HeadersIntoIter {
            inner: self.map.into_iter(),
        }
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
    fn test_typed_getters_parse_and_fall_back() {
        let mut h = Headers::new();
        h.insert("Content-Length", "1024");
        h.insert("x-oss-tagging-count", "2");
        h.insert("x-oss-delete-marker", "true");
        h.insert("x-oss-bad-number", "not-a-number");

        // Parsed values, looked up case-insensitively.
        assert_eq!(h.as_i64_or("CONTENT-LENGTH", -1), 1024);
        assert_eq!(h.as_i32_or("X-Oss-Tagging-Count", -1), 2);
        assert!(h.as_bool_or("X-OSS-DELETE-MARKER", false));

        // Absent headers fall back to the caller's default.
        assert_eq!(h.as_i64_or("x-oss-missing", -1), -1);
        assert_eq!(h.as_i32_or("x-oss-missing", -1), -1);
        assert!(!h.as_bool_or("x-oss-missing", false));

        // Malformed values fall back too, never panic.
        assert_eq!(h.as_i64_or("x-oss-bad-number", -1), -1);
        assert_eq!(h.as_i32_or("x-oss-bad-number", 0), 0);
        assert!(h.as_bool_or("x-oss-bad-number", true));
    }

    #[test]
    fn test_as_http_date_parses_the_header_forms() {
        let mut h = Headers::new();
        h.insert("Last-Modified", "Fri, 13 Nov 2015 14:47:53 GMT");
        h.insert("x-oss-bad-date", "not-a-date");

        let expected = DateTime::parse_from_rfc3339("2015-11-13T14:47:53Z")
            .unwrap()
            .into();
        assert_eq!(h.as_http_date("last-modified"), Some(expected));
        assert_eq!(h.as_http_date("x-oss-bad-date"), None);
        assert_eq!(h.as_http_date("x-oss-missing"), None);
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
    fn test_into_iterator_yields_owned_pairs() {
        let mut h = Headers::new();
        h.insert("Content-Type", "text/plain");
        h.insert("X-Oss-Meta-Author", "alice");
        let mut pairs: Vec<(String, String)> = h.into_iter().collect();
        pairs.sort();
        assert_eq!(
            pairs,
            vec![
                ("Content-Type".to_string(), "text/plain".to_string()),
                ("X-Oss-Meta-Author".to_string(), "alice".to_string()),
            ]
        );
    }

    #[test]
    fn test_owned_names_keep_spelling() {
        let mut h = Headers::new();
        h.insert(String::from("x-oss-request-id"), "req-id");
        h.insert(String::from("Content-Type"), "text/plain");
        assert_eq!(h.get("X-OSS-REQUEST-ID"), Some("req-id"));
        assert_eq!(h.get("content-type"), Some("text/plain"));

        let mut pairs: Vec<(String, String)> = h.into_iter().collect();
        pairs.sort();
        assert_eq!(
            pairs,
            vec![
                ("Content-Type".to_string(), "text/plain".to_string()),
                ("x-oss-request-id".to_string(), "req-id".to_string()),
            ]
        );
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
