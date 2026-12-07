use std::fmt::Write;

/// Bytes that percent-escaping leaves untouched.
fn is_unreserved(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.' | b'_' | b'~')
}

/// Escapes a path by replacing bytes that need to be escaped with their
/// percent-encoded representation. If `encode_sep` is `true`, the path
/// separator '/' will also be percent-encoded.
pub(crate) fn escape_path(path: &str, encode_sep: bool) -> String {
    let mut escaped = String::with_capacity(path.len());
    for byte in path.bytes() {
        if is_unreserved(byte) || (byte == b'/' && !encode_sep) {
            escaped.push(byte as char);
        } else {
            let _ = write!(escaped, "%{byte:02X}");
        }
    }
    escaped
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_escape_path_no_escape() {
        let path = "abc-123";
        let encoded = escape_path(path, true);
        assert_eq!(encoded, "abc-123");
    }

    #[test]
    fn test_escape_path_escape() {
        let path = "abc!@#";
        let encoded = escape_path(path, true);
        assert_eq!(encoded, "abc%21%40%23");
    }

    #[test]
    fn test_escape_path_no_encode_sep() {
        let path = "abc/123";
        let encoded = escape_path(path, false);
        assert_eq!(encoded, "abc/123");
    }

    #[test]
    fn test_escape_path_encode_sep() {
        let path = "abc/123";
        let encoded = escape_path(path, true);
        assert_eq!(encoded, "abc%2F123");
    }

    #[test]
    fn test_escape_path_utf8() {
        let path = "示例/文件 1.txt";
        let encoded = escape_path(path, true);
        assert_eq!(encoded, "%E7%A4%BA%E4%BE%8B%2F%E6%96%87%E4%BB%B6%201.txt");
    }
}
