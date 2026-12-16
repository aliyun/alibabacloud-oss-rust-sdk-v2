//! Shared sample configuration and helpers.
//!
//! Samples take `--region`, `--account-id`, `--bucket` and optional `--endpoint`
//! arguments, and credentials are read from the `OSS_ACCESS_KEY_ID` /
//! `OSS_ACCESS_KEY_SECRET` environment variables via
//! `EnvironmentVariableCredentialsProvider`.
//!
//! `--account-id` is required: the client turns the short name into
//! `{bucket}-{account-id}-{region}-{suffix}` and signs that name. `--bucket` is the
//! short name, not the physical one.

use std::sync::Arc;

use alibabacloud_oss_sdk_rust_v2::ServiceError;
use alibabacloud_oss_sdk_rust_v2::agentic::AgenticBucketClient;
use alibabacloud_oss_sdk_rust_v2::agentic::BucketSpaceHelper;
use alibabacloud_oss_sdk_rust_v2::agentic::new_bucket_space_client;
use alibabacloud_oss_sdk_rust_v2::client::Client;
use alibabacloud_oss_sdk_rust_v2::config::Config;
use alibabacloud_oss_sdk_rust_v2::credential::EnvironmentVariableCredentialsProvider;

pub type SampleError = Box<dyn std::error::Error + Send + Sync>;

/// The suffix an agentic bucket name resolves to; a bucket space of the same short
/// name resolves with `bs-apsr`.
pub const AGENTIC_SUFFIX: &str = "ab-apsr";

#[derive(Default)]
pub struct Args {
    pub region: String,
    pub endpoint: String,
    pub bucket: String,
    pub key: String,
    /// The account the name templates expand with.
    pub account_id: String,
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
            "--account-id" => args.account_id = iter.next().unwrap_or_default(),
            _ => {}
        }
    }
    args
}

/// Reads an extra sample-specific flag, e.g. `--quota <bytes>`.
pub fn extra_arg(name: &str) -> Option<String> {
    let mut iter = std::env::args().skip(1);
    while let Some(arg) = iter.next() {
        if arg == name {
            return iter.next();
        }
    }
    None
}

/// Returns the x-oss-request-id recorded in a result's headers.
pub fn request_id(headers: &alibabacloud_oss_sdk_rust_v2::Headers) -> &str {
    headers.get("x-oss-request-id").unwrap_or("")
}

pub fn print_usage_and_exit(extra: &str) -> ! {
    eprintln!(
        "Usage: <sample> --region <region>{} [--endpoint <endpoint>]",
        extra
    );
    std::process::exit(1);
}

/// Builds the config both agentic clients share: an account id next to the region.
fn agentic_config(args: &Args) -> Config {
    let mut config = Config::default()
        .with_region(&args.region)
        .with_account_id(&args.account_id)
        .with_credentials_provider(Arc::new(EnvironmentVariableCredentialsProvider::new()));
    if !args.endpoint.is_empty() {
        config = config.with_endpoint(&args.endpoint);
    }
    config
}

/// The client of the agentic bucket itself, which carries the agentic operations.
pub fn create_agentic_client(args: &Args) -> AgenticBucketClient {
    AgenticBucketClient::new(&agentic_config(args)).expect("failed to create agentic client")
}

/// An ordinary client whose bucket names are bucket spaces; the bucket and object
/// APIs reach a space without a spelled-out name.
pub fn create_bucket_space_client(args: &Args) -> Client {
    new_bucket_space_client(&agentic_config(args)).expect("failed to create bucket space client")
}

/// Builds the full name of a space from its short prefix, for a plain client.
pub fn create_bucket_space_helper(args: &Args) -> BucketSpaceHelper {
    BucketSpaceHelper::new(&agentic_config(args))
}

/// A client that knows nothing about agentic names; a space is addressed by the full name
/// the helper builds.
pub fn create_plain_client(args: &Args) -> Client {
    Client::new(&agentic_config(args)).expect("failed to create plain client")
}

/// The full physical name of an agentic bucket, for the requests that carry a
/// parent name.
pub fn agentic_bucket_name(args: &Args, prefix: &str) -> String {
    format!(
        "{prefix}-{}-{}-{AGENTIC_SUFFIX}",
        args.account_id, args.region
    )
}

/// Prints an operation failure with the OSS error code, message, EC and
/// request id when the error is a service error.
pub fn print_error(operation: &str, err: &SampleError) {
    if let Some(e) = err.downcast_ref::<ServiceError>() {
        eprintln!(
            "{} fail, status: {}, code: {}, message: {}, ec: {}, requestId: {}",
            operation,
            e.status_code(),
            e.error_code(),
            e.error_message(),
            e.ec(),
            e.request_id()
        );
    } else {
        eprintln!("{} fail, error: {}", operation, err);
    }
}
