//! Demonstrates: Check whether a bucket exists, from the answer it gives.
//!
//! Run: cargo run --bin is_bucket_exist -- --region <region> --bucket <bucket>

use oss_samples_api::common;

#[tokio::main]
async fn main() {
    let args = common::parse_args();
    if args.region.is_empty() || args.bucket.is_empty() {
        common::print_usage_and_exit(" --bucket <bucket>");
    }
    let client = common::create_client(&args);

    match client.is_bucket_exist(&args.bucket).await {
        Ok(exist) => {
            if exist {
                println!("bucket {} exists", args.bucket);
            } else {
                println!("bucket {} does not exist", args.bucket);
            }
        }
        Err(e) => {
            common::print_error("IsBucketExist", &e);
            std::process::exit(1);
        }
    }
}
