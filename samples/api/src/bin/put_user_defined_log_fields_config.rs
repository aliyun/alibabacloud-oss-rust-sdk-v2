//! Demonstrates: Configure the custom fields of the real-time logs of a bucket.
//!
//! Run: cargo run --bin put_user_defined_log_fields_config -- --region <region> \
//!          --bucket <bucket> [--headers <a,b>] [--params <c,d>]

use oss_samples_api::common;

use alibabacloud_oss_sdk_rust_v2::models::{
    LoggingHeaderSet, LoggingParamSet, PutUserDefinedLogFieldsConfigRequest,
    UserDefinedLogFieldsConfiguration,
};

/// Splits a comma separated list, dropping the empty items it may contain.
fn split_list(value: &str) -> Vec<String> {
    value
        .split(',')
        .filter(|item| !item.is_empty())
        .map(ToString::to_string)
        .collect()
}

#[tokio::main]
async fn main() {
    let args = common::parse_args();
    if args.region.is_empty() || args.bucket.is_empty() {
        common::print_usage_and_exit(" --bucket <bucket> [--headers <a,b>] [--params <c,d>]");
    }
    let client = common::create_client(&args);
    // Names have to be lowercase: the service writes them into the log entry as is.
    let headers = common::extra_arg("--headers").map(|value| split_list(&value));
    let parameters = common::extra_arg("--params").map(|value| split_list(&value));

    match client
        .put_user_defined_log_fields_config(&PutUserDefinedLogFieldsConfigRequest {
            bucket: Some(args.bucket),
            user_defined_log_fields_configuration: Some(UserDefinedLogFieldsConfiguration {
                header_set: headers.clone().map(|headers| LoggingHeaderSet { headers }),
                param_set: parameters
                    .clone()
                    .map(|parameters| LoggingParamSet { parameters }),
            }),
            ..Default::default()
        })
        .await
    {
        Ok(result) => {
            println!(
                "status code: {}, requestId: {}, headers: {:?}, parameters: {:?}",
                result.status(),
                common::request_id(result.headers()),
                headers,
                parameters
            );
        }
        Err(e) => {
            common::print_error("PutUserDefinedLogFieldsConfig", &e);
            std::process::exit(1);
        }
    }
}
