//! Demonstrates: Check whether an object exists, without reading its content.
//!
//! Run: cargo run --bin is_object_exist -- --region <region> --bucket <bucket> --key <key>

use oss_samples_api::common;

#[tokio::main]
async fn main() {
    let args = common::parse_args();
    if args.region.is_empty() || args.bucket.is_empty() || args.key.is_empty() {
        common::print_usage_and_exit(" --bucket <bucket> --key <key>");
    }
    let client = common::create_client(&args);

    match client.is_object_exist(&args.bucket, &args.key).await {
        Ok(exist) => {
            if exist {
                println!("object {} exists", args.key);
            } else {
                println!("object {} does not exist", args.key);
            }
        }
        Err(e) => {
            common::print_error("IsObjectExist", &e);
            std::process::exit(1);
        }
    }
}
