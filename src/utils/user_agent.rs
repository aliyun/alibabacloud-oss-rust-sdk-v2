use std::sync::OnceLock;

/// The `User-Agent` value used when the client configuration does not set one.
pub(crate) fn default_user_agent() -> &'static str {
    static USER_AGENT: OnceLock<String> = OnceLock::new();
    USER_AGENT.get_or_init(build_default_user_agent)
}

fn build_default_user_agent() -> String {
    format!(
        "{}/{} ({}/{}/{};{})",
        option_env!("CARGO_PKG_NAME").unwrap_or("alibabacloud-oss-sdk-rust-v2"),
        option_env!("CARGO_PKG_VERSION").unwrap_or("1.0.0"),
        std::env::consts::OS,
        match std::env::consts::OS {
            "windows" => option_env!("WINDOWS_VERSION").unwrap_or("-"),
            _ => option_env!("UNIX_KERNEL_RELEASE").unwrap_or("-"),
        },
        std::env::consts::ARCH,
        option_env!("RUSTC_VERSION").unwrap_or("-"),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_user_agent() {
        println!("{}", default_user_agent());
        assert!(default_user_agent().starts_with("alibabacloud-oss-sdk-rust-v2/"));
    }
}
