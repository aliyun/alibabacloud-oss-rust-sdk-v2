//! Demonstrates: Query who pays the request and traffic fees of a bucket.
//!
//! Run: cargo run --bin get_bucket_request_payment -- --region <region> --bucket <bucket>

use oss_samples_api::common;

use alibabacloud_oss_sdk_rust_v2::models::GetBucketRequestPaymentRequest;

#[tokio::main]
async fn main() {
    let args = common::parse_args();
    if args.region.is_empty() || args.bucket.is_empty() {
        common::print_usage_and_exit(" --bucket <bucket>");
    }
    let client = common::create_client(&args);

    match client
        .get_bucket_request_payment(&GetBucketRequestPaymentRequest {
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
            // The setting always carries a value: a bucket that never configured it
            // answers with the default BucketOwner.
            let payer = result
                .request_payment_configuration
                .as_ref()
                .and_then(|configuration| configuration.payer.as_deref());
            println!("payer: {:?}", payer);
        }
        Err(e) => {
            common::print_error("GetBucketRequestPayment", &e);
            std::process::exit(1);
        }
    }
}
