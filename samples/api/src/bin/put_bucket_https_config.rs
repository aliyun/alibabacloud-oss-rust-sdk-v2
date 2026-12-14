//! Demonstrates: Restrict the TLS versions and the cipher suites a bucket is served with.
//!
//! Run: cargo run --bin put_bucket_https_config -- --region <region> --bucket <bucket> \
//!          [--tls-enabled <true|false>] [--tls-versions <a,b>] [--cipher-enabled <true|false>] \
//!          [--strong <true|false>] [--custom <a,b>] [--tls13-custom <a,b>]

use oss_samples_api::common;

use alibabacloud_oss_sdk_rust_v2::models::{
    CipherSuite, HttpsConfiguration, PutBucketHttpsConfigRequest, Tls,
};

/// Splits a comma separated list, dropping the empty items it may contain.
fn split_list(value: &str) -> Vec<String> {
    value
        .split(',')
        .filter(|item| !item.is_empty())
        .map(ToString::to_string)
        .collect()
}

/// Reads a boolean flag, leaving the element out when the value is neither `true` nor `false`.
fn flag(name: &str, default: &str) -> Option<bool> {
    common::extra_arg(name)
        .unwrap_or_else(|| default.to_string())
        .parse::<bool>()
        .ok()
}

#[tokio::main]
async fn main() {
    let args = common::parse_args();
    if args.region.is_empty() || args.bucket.is_empty() {
        common::print_usage_and_exit(
            " --bucket <bucket> [--tls-enabled <true|false>] [--tls-versions <a,b>] \
             [--cipher-enabled <true|false>] [--strong <true|false>] [--custom <a,b>] \
             [--tls13-custom <a,b>]",
        );
    }
    let client = common::create_client(&args);
    // The operation has no Delete counterpart: writing `--tls-enabled false` is how the
    // restriction goes back. The service only knows TLSv1.2 and TLSv1.3 as versions to serve
    // cipher suites over, so a suite set needs TLS management on.
    let versions = common::extra_arg("--tls-versions")
        .unwrap_or_else(|| "TLSv1.2,TLSv1.3".to_string());
    let versions = split_list(&versions);
    let cipher_enabled = common::extra_arg("--cipher-enabled");
    let cipher_suite = cipher_enabled.as_deref().map(|enable| CipherSuite {
        enable: enable.parse::<bool>().ok(),
        strong_cipher_suite: flag("--strong", "true"),
        custom_cipher_suites: common::extra_arg("--custom")
            .map(|value| split_list(&value))
            .unwrap_or_default(),
        tls13_custom_cipher_suites: common::extra_arg("--tls13-custom")
            .map(|value| split_list(&value))
            .unwrap_or_default(),
    });

    match client
        .put_bucket_https_config(&PutBucketHttpsConfigRequest {
            bucket: Some(args.bucket),
            https_configuration: Some(HttpsConfiguration {
                tls: Some(Tls {
                    enable: flag("--tls-enabled", "true"),
                    tls_versions: versions.clone(),
                }),
                cipher_suite,
            }),
            ..Default::default()
        })
        .await
    {
        Ok(result) => {
            println!(
                "status code: {}, requestId: {}, tls enabled: {:?}, versions: {:?}",
                result.status(),
                common::request_id(result.headers()),
                flag("--tls-enabled", "true"),
                versions
            );
        }
        Err(e) => {
            common::print_error("PutBucketHttpsConfig", &e);
            std::process::exit(1);
        }
    }
}
