use base64::engine::general_purpose;
use base64::Engine;

/// Computes the base64-encoded Content-MD5 of a byte array.
pub fn calc_content_md5(data: &[u8]) -> String {
    use md5::{Digest, Md5};
    let mut hasher = Md5::new();
    hasher.update(data);
    general_purpose::STANDARD.encode(hasher.finalize())
}

/// Base64 MD5 digest of an empty body (`calc_content_md5(b"")`).
///
/// Operations that always carry a Content-MD5 header use this constant when
/// they have no request body. Raw uploads (PutObject/UploadPart) and
/// GetObject/HeadObject do not auto-add Content-MD5 at all.
pub const EMPTY_CONTENT_MD5: &str = "1B2M2Y8AsgTpgAmY7PhCfg==";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_calc_content_md5() {
        assert_eq!(calc_content_md5(b"test"), "CY9rzUYh03PK3k6DJie09g==");
    }

    #[test]
    fn test_calc_content_md5_empty() {
        assert_eq!(calc_content_md5(b""), "1B2M2Y8AsgTpgAmY7PhCfg==");
    }
}
