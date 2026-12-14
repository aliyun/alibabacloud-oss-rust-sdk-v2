//! Demonstrates: Configure who pays the request and traffic fees of a bucket.
//!
//! Run: cargo run --bin put_bucket_request_payment -- --region <region> --bucket <bucket> \
//!          [--payer <BucketOwner|Requester>]

use oss_samples_api::common;

use alibabacloud_oss_sdk_rust_v2::models::{
    PutBucketRequestPaymentRequest, RequestPaymentConfiguration,
};

#[tokio::main]
async fn main() {
    let args = common::parse_args();
    if args.region.is_empty() || args.bucket.is_empty() {
        common::print_usage_and_exit(" --bucket <bucket> [--payer <BucketOwner|Requester>]");
    }
    let client = common::create_client(&args);
    // The service validates the value, and it is case-sensitive, so anything outside the
    // two documented spellings comes back as MalformedXML.
    let payer = common::extra_arg("--payer").unwrap_or_else(|| "Requester".to_string());

    match client
        .put_bucket_request_payment(&PutBucketRequestPaymentRequest {
            bucket: Some(args.bucket),
            request_payment_configuration: Some(RequestPaymentConfiguration {
                payer: Some(payer.clone()),
            }),
            ..Default::default()
        })
        .await
    {
        Ok(result) => {
            println!(
                "status code: {}, requestId: {}, payer: {}",
                result.status(),
                common::request_id(result.headers()),
                payer
            );
        }
        Err(e) => {
            common::print_error("PutBucketRequestPayment", &e);
            std::process::exit(1);
        }
    }
}
