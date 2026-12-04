//! Shared sample configuration and helpers.
//!
//! Samples take `--region`, `--bucket`, `--key` and optional `--endpoint`
//! arguments, and credentials are read from the `OSS_ACCESS_KEY_ID` /
//! `OSS_ACCESS_KEY_SECRET` environment variables via
//! `EnvironmentVariableCredentialsProvider`.
#![allow(dead_code)]

use std::sync::Arc;

use alibabacloud_oss_sdk_rust_v2::client::Client;
use alibabacloud_oss_sdk_rust_v2::config::Config;
use alibabacloud_oss_sdk_rust_v2::credential::EnvironmentVariableCredentialsProvider;
use alibabacloud_oss_sdk_rust_v2::{ServiceError, SignatureVersion};

pub type SampleError = Box<dyn std::error::Error + Send + Sync>;

#[derive(Default)]
pub struct Args {
    pub region: String,
    pub endpoint: String,
    pub bucket: String,
    pub key: String,
}

pub fn parse_args() -> Args {
    let mut args = Args::default();
    let mut iter = std::env::args().skip(1);
    while let Some(arg) = iter.next() {
        match arg.as_str() {
            "--region" => args.region = iter.next().unwrap_or_default(),
            "--endpoint" => args.endpoint = iter.next().unwrap_or_default(),
            "--bucket" => args.bucket = iter.next().unwrap_or_default(),
            "--key" => args.key = iter.next().unwrap_or_default(),
            _ => {}
        }
    }
    args
}

/// Reads an extra sample-specific flag, e.g. `--upload-id <id>`.
pub fn extra_arg(name: &str) -> Option<String> {
    let mut iter = std::env::args().skip(1);
    while let Some(arg) = iter.next() {
        if arg == name {
            return iter.next();
        }
    }
    None
}

/// Returns the x-oss-request-id recorded in a result's common headers.
pub fn request_id(common: &alibabacloud_oss_sdk_rust_v2::models::ResultCommon) -> &str {
    common
        .headers
        .get("x-oss-request-id")
        .map(|s| s.as_str())
        .unwrap_or("")
}

pub fn print_usage_and_exit(extra: &str) -> ! {
    eprintln!(
        "Usage: <sample> --region <region>{} [--endpoint <endpoint>]",
        extra
    );
    std::process::exit(1);
}

pub fn create_client(args: &Args) -> Client {
    let mut config = Config::default()
        .with_region(&args.region)
        .with_credentials_provider(Arc::new(EnvironmentVariableCredentialsProvider::new()))
        .with_signature_version(SignatureVersion::V4);
    if !args.endpoint.is_empty() {
        config = config.with_endpoint(&args.endpoint);
    }
    Client::new(&config).expect("failed to create OSS client")
}

/// Prints an operation failure with the OSS error code, message, EC and
/// request id when the error is a service error.
pub fn print_error(operation: &str, err: &SampleError) {
    if let Some(e) = err.downcast_ref::<ServiceError>() {
        eprintln!(
            "{} fail, status: {}, code: {}, message: {}, ec: {}, requestId: {}",
            operation, e.status_code, e.code, e.message, e.ec, e.request_id
        );
    } else {
        eprintln!("{} fail, error: {}", operation, err);
    }
}
