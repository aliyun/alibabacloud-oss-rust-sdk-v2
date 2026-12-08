use std::borrow::Cow;

use percent_encoding::{AsciiSet, NON_ALPHANUMERIC, percent_decode_str, utf8_percent_encode};

/// The bytes url_encode leaves untouched: letters, digits and `-._~`.
const UNRESERVED: &AsciiSet = &NON_ALPHANUMERIC
    .remove(b'-')
    .remove(b'.')
    .remove(b'_')
    .remove(b'~');

/// The bytes url_encode_path leaves untouched: the unreserved set and '/'.
const PATH: &AsciiSet = &UNRESERVED.remove(b'/');

/// Escapes `input` for use in a URL. Only the unreserved set stays literal, so
/// '/', '+', '=' and the space are escaped as well. Query keys and values,
/// signatures and security tokens are escaped with this function.
pub(crate) fn url_encode(input: &str) -> String {
    utf8_percent_encode(input, UNRESERVED).collect()
}

/// Escapes `input` as the path of a URL: like url_encode, except that '/' stays
/// literal, so a multi-segment key keeps its separators readable.
pub(crate) fn url_encode_path(input: &str) -> String {
    utf8_percent_encode(input, PATH).collect()
}

/// Percent-decodes `input`. An escape sequence that is not followed by two
/// hexadecimal digits is kept as it is, and so is the whole of an input whose
/// decoded bytes are not valid UTF-8.
pub(crate) fn url_decode(input: &str) -> Cow<'_, str> {
    percent_decode_str(input)
        .decode_utf8()
        .unwrap_or(Cow::Borrowed(input))
}

/// The query of `url`: the part after the first '?'. The path never carries a
/// bare '?' because url_encode_path escapes it, so the first one separates the
/// query. A URL without a query yields None.
pub(crate) fn url_query(url: &str) -> Option<&str> {
    url.split_once('?').map(|(_, query)| query)
}

/// Splits the query of `url` into its key/value pairs, keeping the escaping as
/// it is on the wire. A pair without '=' yields an empty value. The query of an
/// OSS URL is always written by url_encode, so this escaped form is the
/// canonical one a signature is computed over; unescape with url_decode when
/// the value itself is needed.
pub(crate) fn url_query_pairs(url: &str) -> Vec<(&str, &str)> {
    let Some(query) = url_query(url) else {
        return Vec::new();
    };
    query
        .split('&')
        .filter(|pair| !pair.is_empty())
        .map(|pair| pair.split_once('=').unwrap_or((pair, "")))
        .collect()
}

/// Writes `pairs` as the query of `url`, replacing any query it already had.
/// Keys and values are taken as they are, so they must be escaped already, and
/// a pair with an empty value is written as the bare key. An empty `pairs`
/// leaves the URL without a query.
pub(crate) fn set_url_query<'a, I: IntoIterator<Item = (&'a str, &'a str)>>(
    url: &mut String,
    pairs: I,
) {
    if let Some(position) = url.find('?') {
        url.truncate(position);
    }
    let query = pairs
        .into_iter()
        .map(|(key, value)| {
            if value.is_empty() {
                key.to_string()
            } else {
                format!("{}={}", key, value)
            }
        })
        .collect::<Vec<String>>()
        .join("&");
    if !query.is_empty() {
        url.push('?');
        url.push_str(&query);
    }
}

/// Adds `key` and its escaped `value` to `pairs`, replacing the value of an
/// earlier pair with the same key.
pub(crate) fn upsert_url_query_pair(pairs: &mut Vec<(String, String)>, key: &str, value: &str) {
    let key = url_encode(key);
    let value = url_encode(value);
    match pairs.iter_mut().find(|(k, _)| *k == key) {
        Some(pair) => pair.1.clone_from(&value),
        None => pairs.push((key, value)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_url_encode() {
        let cases = [
            (
                "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789.-_~",
                "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789.-_~",
            ),
            (
                "`@#$%^&+={}[]:;'\\|<>,?/ \"",
                "%60%40%23%24%25%5E%26%2B%3D%7B%7D%5B%5D%3A%3B%27%5C%7C%3C%3E%2C%3F%2F%20%22",
            ),
            ("hello world!", "hello%20world%21"),
            ("~", "~"),
            ("file~name", "file~name"),
            ("", ""),
            ("中文", "%E4%B8%AD%E6%96%87"),
            ("/", "%2F"),
            ("(", "%28"),
            (")", "%29"),
            ("*", "%2A"),
            ("!", "%21"),
            ("\t", "%09"),
            ("\n", "%0A"),
            ("\r", "%0D"),
            ("+", "%2B"),
            ("a+b=c", "a%2Bb%3Dc"),
            (
                "示例/文件 1.txt",
                "%E7%A4%BA%E4%BE%8B%2F%E6%96%87%E4%BB%B6%201.txt",
            ),
        ];
        for (input, want) in cases {
            assert_eq!(url_encode(input), want, "input: {}", input);
        }
    }

    #[test]
    fn test_url_encode_path() {
        let cases = [
            (
                "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789.-_/",
                "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789.-_/",
            ),
            (
                "`@#$%^&+={}[]:;'\\|<>,? \"!()*",
                "%60%40%23%24%25%5E%26%2B%3D%7B%7D%5B%5D%3A%3B%27%5C%7C%3C%3E%2C%3F%20%22%21%28%29%2A",
            ),
            ("hello world!", "hello%20world%21"),
            ("", ""),
            ("~", "~"),
            ("file~name", "file~name"),
            ("path/to/file", "path/to/file"),
            ("中文", "%E4%B8%AD%E6%96%87"),
            ("dir/file name.txt", "dir/file%20name.txt"),
            ("a/b/../c.txt", "a/b/../c.txt"),
            ("100%", "100%25"),
        ];
        for (input, want) in cases {
            assert_eq!(url_encode_path(input), want, "input: {}", input);
        }
    }

    #[test]
    fn test_url_decode() {
        let cases = [
            (
                "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789.-_!()*",
                "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789.-_!()*",
            ),
            (
                "%60%21%40%23%24%25%5E%26%2A%28%29%2B%3D%7B%7D%5B%5D%3A%3B%27%5C%7C%3C%3E%2C%3F%2F%20%22",
                "`!@#$%^&*()+={}[]:;'\\|<>,?/ \"",
            ),
            ("hello%20world%21", "hello world!"),
            ("%20", " "),
            ("hello%20world", "hello world"),
            ("%48%65%6C%6C%6F", "Hello"),
            ("%2f", "/"),
            ("%2F%3a%3A", "/::"),
            ("%21%40%23%24%25", "!@#$%"),
            ("%7E", "~"),
            ("~", "~"),
            ("", ""),
            ("plain-text", "plain-text"),
            ("hello+world", "hello+world"),
            ("+", "+"),
            ("%E4%B8%AD%E6%96%87", "中文"),
            ("%09", "\t"),
            ("%0A", "\n"),
            ("%0D", "\r"),
            ("hello%", "hello%"),
            ("hello%A", "hello%A"),
            ("%", "%"),
            ("x%", "x%"),
            ("%%", "%%"),
            ("a%b", "a%b"),
            ("%G", "%G"),
            ("%GG", "%GG"),
            ("a%20b%c", "a b%c"),
            ("%%20", "% "),
            ("%FF", "%FF"),
            ("%E4%B8", "%E4%B8"),
        ];
        for (input, want) in cases {
            assert_eq!(url_decode(input), want, "input: {}", input);
        }
    }

    #[test]
    fn test_url_encode_decode_round_trip() {
        let keys = [
            "hello world",
            "path/to/file name",
            "中文测试",
            "special!@#$%^&*()",
            "~tilde~test~",
            "\t\n\r",
            "key=value&foo=bar",
            "a/b/c.txt",
            "a%b",
            "a+b=c&d",
            "中文/文件 名#1?2",
        ];
        for key in keys {
            assert_eq!(url_decode(&url_encode(key)).as_ref(), key, "key: {}", key);
            assert_eq!(
                url_decode(&url_encode_path(key)).as_ref(),
                key,
                "key: {}",
                key
            );
        }
    }

    #[test]
    fn test_url_query() {
        let cases = [
            ("https://example.com", None),
            ("https://example.com/key", None),
            ("https://example.com/key?", Some("")),
            ("https://example.com/?acl", Some("acl")),
            (
                "https://example.com/key?versionId=1&uploadId=2",
                Some("versionId=1&uploadId=2"),
            ),
            ("https://example.com/a?b?c", Some("b?c")),
        ];
        for (input, want) in cases {
            assert_eq!(url_query(input), want, "input: {}", input);
        }
    }

    #[test]
    fn test_url_query_pairs() {
        let cases: [(&str, Vec<(&str, &str)>); 9] = [
            ("https://example.com", Vec::new()),
            ("https://example.com/key", Vec::new()),
            ("https://example.com/key?", Vec::new()),
            ("https://example.com/?acl", vec![("acl", "")]),
            (
                "https://example.com/?acl&uploadId=1",
                vec![("acl", ""), ("uploadId", "1")],
            ),
            ("https://example.com/?a=1&a=2", vec![("a", "1"), ("a", "2")]),
            (
                "https://example.com/?name=a%20b%2Fc%2Bd%3De",
                vec![("name", "a%20b%2Fc%2Bd%3De")],
            ),
            ("https://example.com/?a=b=c", vec![("a", "b=c")]),
            ("https://example.com/?a&&b=1", vec![("a", ""), ("b", "1")]),
        ];
        for (input, want) in cases {
            assert_eq!(url_query_pairs(input), want, "input: {}", input);
        }
    }

    #[test]
    fn test_set_url_query() {
        fn check(url: &str, pairs: &[(&str, &str)], want: &str) {
            let mut actual = url.to_string();
            set_url_query(&mut actual, pairs.iter().copied());
            assert_eq!(actual, want, "url: {}", url);
        }

        check(
            "https://example.com/key?acl",
            &[],
            "https://example.com/key",
        );
        check(
            "https://example.com/key",
            &[("acl", "")],
            "https://example.com/key?acl",
        );
        check(
            "https://example.com/key?acl",
            &[("versionId", "1"), ("x-oss-signature", "a%2Bb%3Dc")],
            "https://example.com/key?versionId=1&x-oss-signature=a%2Bb%3Dc",
        );
        check(
            "https://example.com/a?b?c",
            &[("d", "1")],
            "https://example.com/a?d=1",
        );
    }

    #[test]
    fn test_upsert_url_query_pair() {
        let mut pairs = vec![("acl".to_string(), String::new())];
        upsert_url_query_pair(&mut pairs, "name", "a b/c");
        assert_eq!(
            pairs,
            vec![
                ("acl".to_string(), String::new()),
                ("name".to_string(), "a%20b%2Fc".to_string()),
            ]
        );

        upsert_url_query_pair(&mut pairs, "name", "other");
        assert_eq!(
            pairs,
            vec![
                ("acl".to_string(), String::new()),
                ("name".to_string(), "other".to_string()),
            ]
        );
    }

    /// A query written by url_encode comes back out of url_query_pairs
    /// unchanged, which is what lets the signers canonicalize it without
    /// decoding and re-encoding it.
    #[test]
    fn test_url_query_pairs_keeps_escaped_form() {
        let params = [
            ("acl", ""),
            ("name", "a b/c+d=e"),
            ("token", "中文/+=*"),
            ("marker", "a%b&c"),
        ];
        let want: Vec<String> = params
            .iter()
            .map(|(k, v)| format!("{}={}", url_encode(k), url_encode(v)))
            .collect();
        let url = format!("https://example.com/key?{}", want.join("&"));
        let got: Vec<String> = url_query_pairs(&url)
            .into_iter()
            .map(|(k, v)| format!("{}={}", k, v))
            .collect();
        assert_eq!(got, want);
    }
}
