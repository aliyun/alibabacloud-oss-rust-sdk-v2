mod logger;
mod output;
mod printer;

pub use self::logger::*;
pub use self::output::*;
pub use self::printer::*;

/// The `Logger` trait defines the behavior of a logger.
pub trait Logger: Send + Sync {
    /// Logs a debug message with the specified format.
    fn debug(&self, format: &str);

    /// Logs an info message with the specified format.
    fn info(&self, format: &str);

    /// Logs a warning message with the specified format.
    fn warn(&self, format: &str);

    /// Logs an error message with the specified format.
    fn error(&self, format: &str);

    /// Returns the log level of the logger.
    fn level(&self) -> LogLevel;
}

/// Represents the log levels, ordered from silent to most verbose.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Default)]
pub enum LogLevel {
    /// No logging. The default.
    #[default]
    Off,
    /// Error level logging.
    Error,
    /// Warning level logging.
    Warn,
    /// Information level logging.
    Info,
    /// Debug level logging.
    Debug,
}

impl From<&str> for LogLevel {
    /// Converts a string to a `LogLevel`.
    ///
    /// # Arguments
    ///
    /// * `s` - The string to convert.
    ///
    /// # Examples
    ///
    /// ```
    /// # use alibabacloud_oss_sdk_rust_v2::log::LogLevel;
    /// #
    /// let level: LogLevel = "error".into();
    /// assert_eq!(level, LogLevel::Error);
    /// ```
    fn from(s: &str) -> Self {
        match s.to_lowercase().as_str() {
            "error" | "err" => LogLevel::Error,
            "warning" | "warn" => LogLevel::Warn,
            "info" | "inf" => LogLevel::Info,
            "debug" | "dbg" => LogLevel::Debug,
            _ => LogLevel::Off,
        }
    }
}

#[cfg(test)]
mod tests_log_level {
    use super::*;

    #[test]
    fn test_log_level_from_str() {
        assert_eq!(LogLevel::from("error"), LogLevel::Error);
        assert_eq!(LogLevel::from("warn"), LogLevel::Warn);
        assert_eq!(LogLevel::from("info"), LogLevel::Info);
        assert_eq!(LogLevel::from("debug"), LogLevel::Debug);
        assert_eq!(LogLevel::from("invalid"), LogLevel::Off);
    }
}
