// Integration tests for region operations: GetBucketLocation, GetBucketStat,
// DescribeRegions.

use crate::common::*;
use crate::env_config_or_skip;

use alibabacloud_oss_sdk_rust_v2::client::Client;
use alibabacloud_oss_sdk_rust_v2::models::{
    DescribeRegionsRequest, GetBucketLocationRequest, GetBucketStatRequest, GetBucketStatResult,
};

/// Reads the statistics of `bucket`.
async fn read_stat(client: &Client, bucket: &str) -> GetBucketStatResult {
    let result = client
        .get_bucket_stat(&GetBucketStatRequest {
            bucket: Some(bucket.to_string()),
            ..Default::default()
        })
        .await
        .expect("get_bucket_stat failed");
    assert_eq!(result.status(), 200);
    result
}

#[tokio::test]
#[serial_test::serial]
async fn test_get_bucket_location() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);

    create_bucket(&client, &bucket).await;

    let result = client
        .get_bucket_location(&GetBucketLocationRequest {
            bucket: Some(bucket.clone()),
            ..Default::default()
        })
        .await
        .expect("get_bucket_location failed");
    assert_eq!(result.status(), 200);
    assert_eq!(result.location_constraint(), format!("oss-{}", cfg.region));

    delete_bucket(&client, &bucket).await;
}

#[tokio::test]
#[serial_test::serial]
async fn test_get_bucket_location_not_exist() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);

    let err = client
        .get_bucket_location(&GetBucketLocationRequest {
            bucket: Some(bucket),
            ..Default::default()
        })
        .await
        .expect_err("the location of a missing bucket should fail");
    let e = service_error(err.as_ref());
    assert_eq!(e.status_code(), 404);
    assert_eq!(e.error_code(), "NoSuchBucket");
}

#[tokio::test]
#[serial_test::serial]
async fn test_get_bucket_stat() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);

    create_bucket(&client, &bucket).await;

    // The counters lag several minutes behind writes, so only the zeros of a
    // freshly created bucket are asserted here.
    let result = read_stat(&client, &bucket).await;
    let stat = result.bucket_stat().expect("a stat body");
    assert_eq!(stat.storage, Some(0));
    assert_eq!(stat.object_count, Some(0));
    assert!(stat.last_modified_time.unwrap_or_default() > 0);

    delete_bucket(&client, &bucket).await;
}

#[tokio::test]
#[serial_test::serial]
async fn test_get_bucket_stat_not_exist() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);

    let err = client
        .get_bucket_stat(&GetBucketStatRequest {
            bucket: Some(bucket),
            ..Default::default()
        })
        .await
        .expect_err("the statistics of a missing bucket should fail");
    let e = service_error(err.as_ref());
    assert_eq!(e.status_code(), 404);
    assert_eq!(e.error_code(), "NoSuchBucket");
}

#[tokio::test]
#[serial_test::serial]
async fn test_describe_regions() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let region = format!("oss-{}", cfg.region);

    let result = client
        .describe_regions(&DescribeRegionsRequest::default())
        .await
        .expect("describe_regions failed");
    assert_eq!(result.status(), 200);
    assert!(!result.region_infos().is_empty());
    for info in result.region_infos() {
        assert!(info.region.as_deref().unwrap_or("").starts_with("oss-"));
        assert!(!info.internet_endpoint.as_deref().unwrap_or("").is_empty());
        assert!(!info.internal_endpoint.as_deref().unwrap_or("").is_empty());
    }
    assert!(
        result
            .region_infos()
            .iter()
            .any(|info| info.region.as_deref() == Some(region.as_str()))
    );

    // The filter narrows the list down to the requested region.
    let result = client
        .describe_regions(&DescribeRegionsRequest {
            regions: Some(region.clone()),
            ..Default::default()
        })
        .await
        .expect("describe_regions with a filter failed");
    assert_eq!(result.region_infos().len(), 1);
    let info = &result.region_infos()[0];
    assert_eq!(info.region.as_deref(), Some(region.as_str()));
    assert_eq!(
        info.internet_endpoint.as_deref(),
        Some(format!("{region}.aliyuncs.com").as_str())
    );
    assert_eq!(
        info.internal_endpoint.as_deref(),
        Some(format!("{region}-internal.aliyuncs.com").as_str())
    );
    assert_eq!(
        info.accelerate_endpoint.as_deref(),
        Some("oss-accelerate.aliyuncs.com")
    );
}
