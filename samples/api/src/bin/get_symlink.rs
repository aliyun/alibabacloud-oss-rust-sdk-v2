//! Demonstrates: Read the object a symbolic link points to.
//!
//! Run: cargo run --bin get_symlink -- --region <region> --bucket <bucket> --key <key>

use oss_samples_api::common;

use alibabacloud_oss_sdk_rust_v2::models::GetSymlinkRequest;

#[tokio::main]
async fn main() {
    let args = common::parse_args();
    if args.region.is_empty() || args.bucket.is_empty() || args.key.is_empty() {
        common::print_usage_and_exit(" --bucket <bucket> --key <key>");
    }
    let client = common::create_client(&args);

    match client
        .get_symlink(&GetSymlinkRequest {
            bucket: Some(args.bucket),
            key: Some(args.key),
            ..Default::default()
        })
        .await
    {
        Ok(result) => {
            // The service reports the target percent-encoded, and the accessor hands
            // the header back verbatim.
            println!(
                "status code: {}, requestId: {}, target: {}, etag: {}",
                result.status(),
                common::request_id(result.headers()),
                result.symlink_target(),
                result.etag()
            );
        }
        Err(e) => {
            common::print_error("GetSymlink", &e);
            std::process::exit(1);
        }
    }
}
