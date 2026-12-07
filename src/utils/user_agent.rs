use std::sync::OnceLock;

/// The `User-Agent` value used when the client configuration does not set one.
pub(crate) fn default_user_agent() -> &'static str {
    static USER_AGENT: OnceLock<String> = OnceLock::new();
    USER_AGENT.get_or_init(build_default_user_agent)
}

/// Builds the default value, formatted as `name/version (os/-/arch;-)`.
/// The `-` fields are the placeholders for the OS release and the compiler version.
fn build_default_user_agent() -> String {
    format!(
        "{}/{} ({}/-/{};-)",
        env!("CARGO_PKG_NAME"),
        env!("CARGO_PKG_VERSION"),
        std::env::consts::OS,
        std::env::consts::ARCH,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_user_agent() {
        let expected = format!(
            "alibabacloud-oss-sdk-rust-v2/1.0.0-dev ({}/-/{};-)",
            std::env::consts::OS,
            std::env::consts::ARCH
        );
        assert_eq!(default_user_agent(), expected);
    }
}
