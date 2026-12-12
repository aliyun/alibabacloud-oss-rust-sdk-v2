//! Demonstrates: Create a symbolic link that points to an existing object.
//!
//! Run: cargo run --bin put_symlink -- --region <region> --bucket <bucket> --key <key> --target <target>

use oss_samples_api::common;

use alibabacloud_oss_sdk_rust_v2::models::PutSymlinkRequest;

#[tokio::main]
async fn main() {
    let args = common::parse_args();
    // The destination is required, and it cannot be a symbolic link itself.
    let target = common::extra_arg("--target").unwrap_or_default();
    if args.region.is_empty() || args.bucket.is_empty() || args.key.is_empty() || target.is_empty()
    {
        common::print_usage_and_exit(" --bucket <bucket> --key <key> --target <target>");
    }
    let client = common::create_client(&args);

    match client
        .put_symlink(&PutSymlinkRequest {
            bucket: Some(args.bucket),
            key: Some(args.key),
            symlink_target: Some(target.clone()),
            ..Default::default()
        })
        .await
    {
        Ok(result) => {
            println!(
                "status code: {}, requestId: {}, target: {}",
                result.status(),
                common::request_id(result.headers()),
                target
            );
        }
        Err(e) => {
            common::print_error("PutSymlink", &e);
            std::process::exit(1);
        }
    }
}
