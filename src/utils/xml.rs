/// Escapes the characters XML reserves in text content.
pub(crate) fn xml_escape(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for ch in value.chars() {
        match ch {
            '"' => out.push_str("&quot;"),
            '&' => out.push_str("&amp;"),
            '\'' => out.push_str("&apos;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '\r' => out.push_str("&#13;"),
            _ => out.push(ch),
        }
    }
    out
}

/// Escapes an object key for XML, which accepts fewer characters than a key
/// may hold: code points below 0x20 become character references and the
/// remaining illegal ones fall back to U+FFFD.
pub(crate) fn xml_escape_key(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for ch in value.chars() {
        let r = ch as u32;
        match ch {
            '"' => out.push_str("&#34;"),
            '\'' => out.push_str("&#39;"),
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '\t' => out.push_str("&#x9;"),
            '\n' => out.push_str("&#xA;"),
            '\r' => out.push_str("&#xD;"),
            _ if is_xml_char(r) => out.push(ch),
            _ if r < 0x20 => {
                out.push_str(&format!("&#x{r:02X};"));
            }
            _ => out.push('\u{FFFD}'),
        }
    }
    out
}

/// The characters XML 1.0 allows, per the Char production of section 2.2.
fn is_xml_char(r: u32) -> bool {
    r == 0x09
        || r == 0x0A
        || r == 0x0D
        || (0x20..=0xD7FF).contains(&r)
        || (0xE000..=0xFFFD).contains(&r)
        || (0x10000..=0x10FFFF).contains(&r)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn xml_escape_escapes_the_reserved_characters() {
        assert_eq!(xml_escape(""), "");
        assert_eq!(xml_escape("\"<"), "&quot;&lt;");
        assert_eq!(xml_escape("abdeef"), "abdeef");
        assert_eq!(
            xml_escape(">abc<efj\"hij'lmn&"),
            "&gt;abc&lt;efj&quot;hij&apos;lmn&amp;"
        );
        assert_eq!(xml_escape("测试"), "测试");
    }

    #[test]
    fn xml_escape_key_uses_the_numeric_forms() {
        assert_eq!(xml_escape_key(""), "");
        assert_eq!(xml_escape_key("abc/def.txt"), "abc/def.txt");
        assert_eq!(
            xml_escape_key(">abc<efj\"hij'lmn&"),
            "&gt;abc&lt;efj&#34;hij&#39;lmn&amp;"
        );
        assert_eq!(xml_escape_key("a\tb\nc\rd"), "a&#x9;b&#xA;c&#xD;d");
        assert_eq!(xml_escape_key("测试"), "测试");
    }

    #[test]
    fn xml_escape_key_replaces_characters_outside_xml() {
        assert_eq!(xml_escape_key("\u{1}k\u{1F}\u{0B}"), "&#x01;k&#x1F;&#x0B;");
        assert_eq!(xml_escape_key("a\u{FFFE}b"), "a\u{FFFD}b");
    }
}
