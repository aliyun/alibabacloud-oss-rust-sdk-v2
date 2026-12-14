// Integration tests for logging functionality

use std::sync::{Arc, RwLock};

use alibabacloud_oss_sdk_rust_v2::log::{
    LogLevel, LogOutput, Logger, StandardLogPrinter, StandardLogger, StringWriter,
};

#[test]
fn test_log_level_variants() {
    // Test all log level variants exist
    let _off = LogLevel::Off;
    let _debug = LogLevel::Debug;
    let _info = LogLevel::Info;
    let _warn = LogLevel::Warn;
    let _error = LogLevel::Error;
}

#[test]
fn test_log_level_default() {
    // An unset level stays silent.
    assert_eq!(LogLevel::default(), LogLevel::Off);
}

#[test]
fn test_log_level_equality() {
    assert_eq!(LogLevel::Debug, LogLevel::Debug);
    assert_eq!(LogLevel::Info, LogLevel::Info);
    assert_ne!(LogLevel::Debug, LogLevel::Info);
}

#[test]
fn test_log_level_debug_format() {
    let level = LogLevel::Info;
    let debug_str = format!("{:?}", level);
    assert!(debug_str.contains("Info"));
}

#[test]
fn test_log_level_from_str() {
    assert_eq!(LogLevel::from("debug"), LogLevel::Debug);
    assert_eq!(LogLevel::from("info"), LogLevel::Info);
    assert_eq!(LogLevel::from("warn"), LogLevel::Warn);
    assert_eq!(LogLevel::from("error"), LogLevel::Error);
    assert_eq!(LogLevel::from("DEBUG"), LogLevel::Debug);
    assert_eq!(LogLevel::from("unknown"), LogLevel::Off);
}

#[test]
fn test_logger_creation() {
    let logger = StandardLogger::new(
        Arc::new(StandardLogPrinter::new(LogOutput::Stdout)),
        LogLevel::Debug,
    );
    assert_eq!(logger.level(), LogLevel::Debug);
}

#[test]
fn test_logger_default_level() {
    let logger = StandardLogger::default();
    assert_eq!(logger.level(), LogLevel::Off);
}

#[test]
fn test_logger_filter_messages() {
    let writer = Arc::new(RwLock::new(StringWriter::new()));
    let logger = StandardLogger::new(
        Arc::new(StandardLogPrinter::new(LogOutput::Custom(writer.clone()))),
        LogLevel::Warn,
    );

    logger.debug("test debug");
    logger.info("test info");
    logger.warn("test warn");
    logger.error("test error");

    // Debug and Info should be filtered out; Warn and Error pass through.
    let logged = writer.read().unwrap().get_logged_string();
    assert!(!logged.contains("test debug"));
    assert!(!logged.contains("test info"));
    assert!(logged.contains("test warn"));
    assert!(logged.contains("test error"));
}
