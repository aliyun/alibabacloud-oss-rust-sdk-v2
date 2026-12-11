use std::collections::HashMap;
use std::path::Path;
use std::sync::OnceLock;

use mime_guess::from_ext;

/// The fallback of `lookup_mime_type`.
const DEFAULT_MIME_TYPE: &str = "application/octet-stream";

/// Built-in extension to MIME type table, consulted before `mime_guess`: it
/// pins the values below for every object name and covers names `mime_guess`
/// resolves incorrectly or does not know. Keys are bare lowercase extensions.
/// https://github.com/abonander/mime_guess/blob/master/src/mime_types.rs
const MIME_TYPES: [(&str, &str); 112] = [
    ("html", "text/html"),
    ("htm", "text/html"),
    ("shtml", "text/html"),
    ("css", "text/css"),
    ("xml", "application/xml"),
    ("gif", "image/gif"),
    ("jpeg", "image/jpeg"),
    ("jpg", "image/jpeg"),
    ("js", "text/javascript"),
    ("atom", "application/atom+xml"),
    ("rss", "application/rss+xml"),
    ("mml", "text/mathml"),
    ("txt", "text/plain"),
    ("jad", "text/vnd.sun.j2me.app-descriptor"),
    ("wml", "text/vnd.wap.wml"),
    ("htc", "text/x-component"),
    ("png", "image/png"),
    ("tif", "image/tiff"),
    ("tiff", "image/tiff"),
    ("wbmp", "image/vnd.wap.wbmp"),
    ("ico", "image/x-icon"),
    ("jng", "image/x-jng"),
    ("bmp", "image/bmp"),
    ("svg", "image/svg+xml"),
    ("svgz", "image/svg+xml"),
    ("webp", "image/webp"),
    ("jar", "application/java-archive"),
    ("war", "application/java-archive"),
    ("ear", "application/java-archive"),
    ("hqx", "application/mac-binhex40"),
    ("doc", "application/msword"),
    ("pdf", "application/pdf"),
    ("ps", "application/postscript"),
    ("eps", "application/postscript"),
    ("ai", "application/postscript"),
    ("rtf", "application/rtf"),
    ("xls", "application/vnd.ms-excel"),
    ("ppt", "application/vnd.ms-powerpoint"),
    ("wmlc", "application/vnd.wap.wmlc"),
    ("kml", "application/vnd.google-earth.kml+xml"),
    ("kmz", "application/vnd.google-earth.kmz"),
    ("7z", "application/x-7z-compressed"),
    ("cco", "application/x-cocoa"),
    ("jardiff", "application/x-java-archive-diff"),
    ("jnlp", "application/x-java-jnlp-file"),
    ("run", "application/x-makeself"),
    ("pl", "application/x-perl"),
    ("pm", "application/x-perl"),
    ("prc", "application/x-pilot"),
    ("pdb", "application/vnd.palm"),
    ("rar", "application/x-rar-compressed"),
    ("rpm", "application/x-redhat-package-manager"),
    ("sea", "application/x-sea"),
    ("swf", "application/x-shockwave-flash"),
    ("sit", "application/x-stuffit"),
    ("tcl", "application/x-tcl"),
    ("tk", "application/x-tcl"),
    ("der", "application/x-x509-ca-cert"),
    ("pem", "application/x-x509-ca-cert"),
    ("crt", "application/x-x509-ca-cert"),
    ("xpi", "application/x-xpinstall"),
    ("xhtml", "application/xhtml+xml"),
    ("zip", "application/zip"),
    ("wgz", "application/x-nokia-widget"),
    ("bin", "application/octet-stream"),
    ("exe", "application/octet-stream"),
    ("dll", "application/octet-stream"),
    ("deb", "application/octet-stream"),
    ("dmg", "application/octet-stream"),
    ("eot", "application/vnd.ms-fontobject"),
    ("iso", "application/octet-stream"),
    ("img", "application/octet-stream"),
    ("msi", "application/octet-stream"),
    ("msp", "application/octet-stream"),
    ("msm", "application/octet-stream"),
    ("mid", "audio/midi"),
    ("midi", "audio/midi"),
    ("kar", "audio/midi"),
    ("mp3", "audio/mpeg"),
    ("ogg", "audio/ogg"),
    ("m4a", "audio/mp4"),
    ("ra", "audio/x-realaudio"),
    ("3gpp", "video/3gpp"),
    ("3gp", "video/3gpp"),
    ("mp4", "video/mp4"),
    ("mpeg", "video/mpeg"),
    ("mpg", "video/mpeg"),
    ("mov", "video/quicktime"),
    ("webm", "video/webm"),
    ("flv", "video/x-flv"),
    ("m4v", "video/x-m4v"),
    ("mng", "video/x-mng"),
    ("asx", "video/x-ms-asf"),
    ("asf", "video/x-ms-asf"),
    ("wmv", "video/x-ms-wmv"),
    ("avi", "video/x-msvideo"),
    ("ts", "video/mp2t"),
    ("m3u8", "application/vnd.apple.mpegurl"),
    ("apk", "application/vnd.android.package-archive"),
    ("json", "application/json"),
    ("mjs", "text/javascript"),
    (
        "docx",
        "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
    ),
    (
        "xlsx",
        "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
    ),
    (
        "pptx",
        "application/vnd.openxmlformats-officedocument.presentationml.presentation",
    ),
    ("dtd", "application/xml-dtd"),
    ("xslt", "application/xslt+xml"),
    ("java", "text/plain"),
    ("prop", "text/plain"),
    ("properties", "text/plain"),
    ("tgz", "application/gzip"),
    ("woff", "font/woff"),
    ("otf", "font/otf"),
];

fn ext_to_mime_type() -> &'static HashMap<&'static str, &'static str> {
    static TABLE: OnceLock<HashMap<&'static str, &'static str>> = OnceLock::new();
    TABLE.get_or_init(|| MIME_TYPES.iter().copied().collect())
}

/// The MIME type of a name, taken from its file extension: the built-in table
/// first, then `mime_guess`, then `fallback`. The extension is compared
/// case-insensitively.
pub(crate) fn lookup_mime_type_or(name: &str, fallback: &str) -> String {
    let ext = Path::new(name)
        .extension()
        .and_then(|ext| ext.to_str())
        .unwrap_or("")
        .to_lowercase();

    if let Some(mime) = ext_to_mime_type().get(ext.as_str()) {
        return (*mime).to_string();
    }

    match from_ext(&ext).first() {
        Some(mime) => mime.essence_str().to_string(),
        None => fallback.to_string(),
    }
}

/// The MIME type of a name, or `application/octet-stream` when no tier
/// recognizes the extension, so the result is always usable as a
/// `Content-Type`.
pub(crate) fn lookup_mime_type(name: &str) -> String {
    lookup_mime_type_or(name, DEFAULT_MIME_TYPE)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_lookup_mime_type_prefers_the_builtin_table() {
        // All four differ from what mime_guess reports, so they only hold when
        // the table is consulted first.
        assert_eq!(lookup_mime_type("a.xml"), "application/xml");
        assert_eq!(lookup_mime_type("a.m4a"), "audio/mp4");
        assert_eq!(lookup_mime_type("a.ts"), "video/mp2t");
        assert_eq!(
            lookup_mime_type("a.rpm"),
            "application/x-redhat-package-manager"
        );
    }

    #[test]
    fn test_lookup_mime_type_falls_back_to_mime_guess() {
        assert_eq!(lookup_mime_type("a.flac"), "audio/flac");
        assert_eq!(lookup_mime_type("a.heic"), "image/heic");
        assert_eq!(lookup_mime_type("a.mkv"), "video/x-matroska");
    }

    #[test]
    fn test_lookup_mime_type_falls_back_to_the_default() {
        assert_eq!(lookup_mime_type("LICENSE"), DEFAULT_MIME_TYPE);
        assert_eq!(lookup_mime_type("a.unknownext"), DEFAULT_MIME_TYPE);
        assert_eq!(lookup_mime_type("a."), DEFAULT_MIME_TYPE);
        assert_eq!(lookup_mime_type(""), DEFAULT_MIME_TYPE);
    }

    #[test]
    fn test_lookup_mime_type_or_uses_the_given_fallback() {
        // A recognized extension wins over the fallback.
        assert_eq!(lookup_mime_type_or("a.html", "text/plain"), "text/html");
        assert_eq!(lookup_mime_type_or("a.flac", "text/plain"), "audio/flac");

        // An unrecognized one yields the fallback.
        assert_eq!(lookup_mime_type_or("LICENSE", "text/plain"), "text/plain");
        assert_eq!(lookup_mime_type_or("a.unknownext", ""), "");
    }

    #[test]
    fn test_lookup_mime_type_ignores_case_and_directories() {
        assert_eq!(lookup_mime_type("A.PDF"), "application/pdf");
        assert_eq!(lookup_mime_type("dir/sub/a.html"), "text/html");
    }

    #[test]
    fn test_builtin_table_entries_are_well_formed() {
        let mut seen = std::collections::HashSet::new();
        for (key, value) in MIME_TYPES {
            assert!(seen.insert(key), "duplicate key {key}");
            assert!(
                key.bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit()),
                "malformed key {key:?}"
            );
            assert!(!value.is_empty(), "empty value for {key}");
        }
    }
}
