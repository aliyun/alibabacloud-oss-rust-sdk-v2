//! Demonstrates: Restore a Cold Archive object so that it can be read.
//!
//! Run: cargo run --bin restore_object -- --region <region> --bucket <bucket> --key <key> [--days <days>] [--tier <tier>]

use oss_samples_api::common;

use alibabacloud_oss_sdk_rust_v2::models::{JobParameters, RestoreObjectRequest, RestoreRequest};

#[tokio::main]
async fn main() {
    let args = common::parse_args();
    if args.region.is_empty() || args.bucket.is_empty() || args.key.is_empty() {
        common::print_usage_and_exit(
            " --bucket <bucket> --key <key> [--days <days>] [--tier <tier>]",
        );
    }
    let client = common::create_client(&args);

    // `days` is how long the object stays readable once the task finished, and
    // `tier` how fast the task runs. Both belong to the `<RestoreRequest>` body,
    // which can be left out entirely to restore with the defaults.
    let days = common::extra_arg("--days").and_then(|value| value.parse::<i64>().ok());
    let tier = common::extra_arg("--tier");
    let restore_request = if days.is_some() || tier.is_some() {
        Some(RestoreRequest {
            days,
            job_parameters: tier.map(|value| JobParameters { tier: Some(value) }),
        })
    } else {
        None
    };

    match client
        .restore_object(&RestoreObjectRequest {
            bucket: Some(args.bucket),
            key: Some(args.key),
            restore_request,
            ..Default::default()
        })
        .await
    {
        Ok(result) => {
            // 202 means the task started; the object is readable only once it
            // finished, which the object's own restore state reports.
            println!(
                "status code: {}, requestId: {}, restorePriority: {:?}",
                result.status(),
                common::request_id(result.headers()),
                result.restore_priority()
            );
        }
        Err(e) => {
            common::print_error("RestoreObject", &e);
            std::process::exit(1);
        }
    }
}
