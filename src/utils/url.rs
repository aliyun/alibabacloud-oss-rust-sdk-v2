use std::borrow::Cow;

use percent_encoding::{percent_decode_str, utf8_percent_encode, AsciiSet, NON_ALPHANUMERIC};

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
            ("abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789.-_/", "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789.-_/"),
            ("`@#$%^&+={}[]:;'\\|<>,? \"!()*", "%60%40%23%24%25%5E%26%2B%3D%7B%7D%5B%5D%3A%3B%27%5C%7C%3C%3E%2C%3F%20%22%21%28%29%2A"),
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
            ("abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789.-_!()*", "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789.-_!()*"),
            ("%60%21%40%23%24%25%5E%26%2A%28%29%2B%3D%7B%7D%5B%5D%3A%3B%27%5C%7C%3C%3E%2C%3F%2F%20%22", "`!@#$%^&*()+={}[]:;'\\|<>,?/ \""),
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
}
