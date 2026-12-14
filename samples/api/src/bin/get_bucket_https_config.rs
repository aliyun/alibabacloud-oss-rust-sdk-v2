//! Demonstrates: Query the TLS versions and the cipher suites a bucket is served with.
//!
//! Run: cargo run --bin get_bucket_https_config -- --region <region> --bucket <bucket>

use oss_samples_api::common;

use alibabacloud_oss_sdk_rust_v2::models::GetBucketHttpsConfigRequest;

#[tokio::main]
async fn main() {
    let args = common::parse_args();
    if args.region.is_empty() || args.bucket.is_empty() {
        common::print_usage_and_exit(" --bucket <bucket>");
    }
    let client = common::create_client(&args);

    match client
        .get_bucket_https_config(&GetBucketHttpsConfigRequest {
            bucket: Some(args.bucket),
            ..Default::default()
        })
        .await
    {
        Ok(result) => {
            println!(
                "status code: {}, requestId: {}",
                result.status(),
                common::request_id(result.headers())
            );
            // A bucket that never carried the configuration is not readable at all: the read
            // answers with NoSuchHttpsConfig, so reaching here means somebody has written it.
            let configuration = result.https_configuration.unwrap_or_default();
            // The answer carries both containers once the setting is written, so the suites a
            // bucket never named read back as a disabled container.
            if let Some(tls) = configuration.tls.as_ref() {
                println!(
                    "tls enabled: {:?}, versions: {:?}",
                    tls.enable, tls.tls_versions
                );
            }
            if let Some(cipher_suite) = configuration.cipher_suite.as_ref() {
                println!(
                    "cipher suite enabled: {:?}, strong: {:?}, custom: {:?}, tls13 custom: {:?}",
                    cipher_suite.enable,
                    cipher_suite.strong_cipher_suite,
                    cipher_suite.custom_cipher_suites,
                    cipher_suite.tls13_custom_cipher_suites
                );
            }
        }
        Err(e) => {
            common::print_error("GetBucketHttpsConfig", &e);
            std::process::exit(1);
        }
    }
}
