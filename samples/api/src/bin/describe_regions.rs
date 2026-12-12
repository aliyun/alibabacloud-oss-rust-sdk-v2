//! Demonstrates: List the regions and endpoints that OSS provides.
//!
//! Run: cargo run --bin describe_regions -- --region <region> [--regions <region-ids>]

use oss_samples_api::common;

use alibabacloud_oss_sdk_rust_v2::models::DescribeRegionsRequest;

#[tokio::main]
async fn main() {
    let args = common::parse_args();
    if args.region.is_empty() {
        common::print_usage_and_exit("");
    }
    let client = common::create_client(&args);

    match client
        .describe_regions(&DescribeRegionsRequest {
            regions: common::extra_arg("--regions"),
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
            for info in result.region_infos() {
                println!(
                    "region: {:?}, internetEndpoint: {:?}, internalEndpoint: {:?}",
                    info.region, info.internet_endpoint, info.internal_endpoint
                );
            }
        }
        Err(e) => {
            common::print_error("DescribeRegions", &e);
            std::process::exit(1);
        }
    }
}
