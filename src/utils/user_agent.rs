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
        option_env!("CARGO_PKG_NAME").unwrap_or("alibabacloud-oss-sdk-rust-v2"),
        option_env!("CARGO_PKG_VERSION").unwrap_or("1.0.0"),
        std::env::consts::OS,
        std::env::consts::ARCH,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_user_agent() {
        let expected_suffix = format!(" ({}/-/{};-)", std::env::consts::OS, std::env::consts::ARCH);
        assert!(default_user_agent().starts_with("alibabacloud-oss-sdk-rust-v2/"));
        assert!(default_user_agent().ends_with(&expected_suffix));
    }
}
