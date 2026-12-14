//! Demonstrates: Read the custom fields of the real-time logs of a bucket.
//!
//! Run: cargo run --bin get_user_defined_log_fields_config -- --region <region> --bucket <bucket>

use oss_samples_api::common;

use alibabacloud_oss_sdk_rust_v2::models::GetUserDefinedLogFieldsConfigRequest;

#[tokio::main]
async fn main() {
    let args = common::parse_args();
    if args.region.is_empty() || args.bucket.is_empty() {
        common::print_usage_and_exit(" --bucket <bucket>");
    }
    let client = common::create_client(&args);

    match client
        .get_user_defined_log_fields_config(&GetUserDefinedLogFieldsConfigRequest {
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
            // A bucket without any custom field answers 404 instead, which lands in
            // the error branch below.
            let configuration = result
                .user_defined_log_fields_configuration
                .as_ref()
                .filter(|state| state.header_set.is_some() || state.param_set.is_some());
            match configuration {
                Some(configuration) => println!(
                    "headers: {:?}, parameters: {:?}",
                    configuration
                        .header_set
                        .as_ref()
                        .map(|set| set.headers.clone())
                        .unwrap_or_default(),
                    configuration
                        .param_set
                        .as_ref()
                        .map(|set| set.parameters.clone())
                        .unwrap_or_default()
                ),
                None => println!("log fields: not configured"),
            }
        }
        Err(e) => {
            common::print_error("GetUserDefinedLogFieldsConfig", &e);
            std::process::exit(1);
        }
    }
}
