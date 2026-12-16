//! Public enum and flag types shared across the client, config and signer.

/// The URL style used to address a bucket.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum UrlStyle {
    #[default]
    VirtualHosted,
    Path,
    CName,
    /// The bucket name reaches the endpoint as a short `{bucket}-alias-...` host
    /// label instead of the full one. Only the agentic clients address this way.
    VirtualHostedAlias,
}

impl UrlStyle {
    pub fn as_str(&self) -> &'static str {
        match self {
            UrlStyle::VirtualHosted => "virtual-hosted-style",
            UrlStyle::Path => "path-style",
            UrlStyle::CName => "cname-style",
            UrlStyle::VirtualHostedAlias => "virtual-hosted-alias-style",
        }
    }
}

bitflags::bitflags! {
    /// Client feature flags.
    #[derive(Clone)]
    pub struct FeatureFlags: u32 {
        /// If the client time is different from server time by more than about 15 minutes, the
        /// requests your application makes will be signed with the incorrect time, and the server
        /// will reject them. The feature to help to identify this case, and SDK will correct for
        /// clock skew.
        const CORRECT_CLOCK_SKEW = 1 << 0;
        /// Content-Type is automatically added based on the object name if not specified. This
        /// feature takes effect for PutObject, AppendObject and InitiateMultipartUpload
        const AUTO_DETECT_MIME_TYPE = 1 << 1;
        /// Check data integrity of uploads via the crc64. This feature takes effect for PutObject,
        /// AppendObject, UploadPart, Uploader.UploadFrom and Uploader.UploadFile
        const ENABLE_CRC64_CHECK_UPLOAD = 1 << 2;
        /// Check data integrity of downloads via the crc64. This feature takes effect for
        /// Downloader.DownloadFile
        const ENABLE_CRC64_CHECK_DOWNLOAD = 1 << 3;
        const DEFAULT = Self::CORRECT_CLOCK_SKEW.bits() |
                        Self::AUTO_DETECT_MIME_TYPE.bits() |
                        Self::ENABLE_CRC64_CHECK_UPLOAD.bits() |
                        Self::ENABLE_CRC64_CHECK_DOWNLOAD.bits();
    }
}

impl Default for FeatureFlags {
    fn default() -> Self {
        FeatureFlags::DEFAULT
    }
}

/// The signature version used to sign requests.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SignatureVersion {
    V1,
    V4,
}

impl SignatureVersion {
    pub fn as_str(&self) -> &'static str {
        match self {
            SignatureVersion::V4 => "OSS Signature Version 4",
            SignatureVersion::V1 => "OSS Signature Version 1",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_url_style_as_str() {
        assert_eq!(UrlStyle::VirtualHosted.as_str(), "virtual-hosted-style");
        assert_eq!(UrlStyle::Path.as_str(), "path-style");
        assert_eq!(UrlStyle::CName.as_str(), "cname-style");
        assert_eq!(
            UrlStyle::VirtualHostedAlias.as_str(),
            "virtual-hosted-alias-style"
        );
    }

    #[test]
    fn test_signature_version_as_str() {
        assert_eq!(SignatureVersion::V1.as_str(), "OSS Signature Version 1");
        assert_eq!(SignatureVersion::V4.as_str(), "OSS Signature Version 4");
    }

    #[test]
    fn test_feature_flags_default() {
        assert_eq!(
            FeatureFlags::DEFAULT.bits(),
            (1 << 0) | (1 << 1) | (1 << 2) | (1 << 3)
        );
        assert_eq!(FeatureFlags::default().bits(), FeatureFlags::DEFAULT.bits());
    }
}
