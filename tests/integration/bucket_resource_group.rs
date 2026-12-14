// Integration tests for the bucket resource group operations:
// PutBucketResourceGroup and GetBucketResourceGroup.

use crate::common::*;
use crate::env_config_or_skip;

use alibabacloud_oss_sdk_rust_v2::SignatureVersion;
use alibabacloud_oss_sdk_rust_v2::client::Client;
use alibabacloud_oss_sdk_rust_v2::models::{
    BucketResourceGroupConfiguration, GetBucketInfoRequest, GetBucketResourceGroupRequest,
    PutBucketRequest, PutBucketResourceGroupRequest,
};

async fn read_id(client: &Client, bucket: &str) -> String {
    let result = client
        .get_bucket_resource_group(&GetBucketResourceGroupRequest {
            bucket: Some(bucket.to_string()),
            ..Default::default()
        })
        .await
        .expect("get_bucket_resource_group failed");
    assert_eq!(result.status(), 200);
    assert!(result.headers().get("x-oss-request-id").is_some());
    result
        .bucket_resource_group_configuration
        .expect("a BucketResourceGroupConfiguration body")
        .resource_group_id
        .expect("the ResourceGroupId element")
}

async fn put_id(client: &Client, bucket: &str, id: &str) {
    let result = client
        .put_bucket_resource_group(&PutBucketResourceGroupRequest {
            bucket: Some(bucket.to_string()),
            bucket_resource_group_configuration: Some(BucketResourceGroupConfiguration {
                resource_group_id: Some(id.to_string()),
            }),
            ..Default::default()
        })
        .await
        .expect("put_bucket_resource_group failed");
    assert_eq!(result.status(), 200);
    assert!(result.headers().get("x-oss-request-id").is_some());
}

#[tokio::test]
#[serial_test::serial]
async fn test_put_get_bucket_resource_group() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);

    create_bucket(&client, &bucket).await;

    // A bucket belongs to a resource group whether or not anyone moved it, so the read
    // answers with the default group of the account instead of failing the way an unset
    // logging or encryption configuration does.
    let id = read_id(&client, &bucket).await;
    assert!(!id.is_empty());

    // The id GetBucketInfo reports for the same bucket is the identical one.
    let info = client
        .get_bucket_info(&GetBucketInfoRequest {
            bucket: Some(bucket.clone()),
            ..Default::default()
        })
        .await
        .expect("get_bucket_info failed");
    assert_eq!(
        info.bucket_info
            .expect("a Bucket element")
            .resource_group_id
            .as_deref(),
        Some(id.as_str())
    );

    put_id(&client, &bucket, &id).await;
    assert_eq!(read_id(&client, &bucket).await, id);

    delete_bucket(&client, &bucket).await;
}

/// Moving back has no Delete operation to lean on: it is a write, and the service accepts an
/// empty `ResourceGroupId` as one. What it refuses is a body that leaves the element out
/// altogether, which the SDK serializes faithfully rather than filters.
#[tokio::test]
#[serial_test::serial]
async fn test_put_bucket_resource_group_moves_with_an_empty_id() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);

    create_bucket(&client, &bucket).await;
    let id = read_id(&client, &bucket).await;

    put_id(&client, &bucket, "").await;
    assert_eq!(read_id(&client, &bucket).await, id);

    let err = client
        .put_bucket_resource_group(&PutBucketResourceGroupRequest {
            bucket: Some(bucket.clone()),
            bucket_resource_group_configuration: Some(BucketResourceGroupConfiguration::default()),
            ..Default::default()
        })
        .await
        .expect_err("the service should refuse a body without the element");
    let e = service_error(err.as_ref());
    assert_eq!(e.status_code(), 400);
    assert_eq!(e.error_code(), "MalformedXML");
    assert_eq!(e.ec(), "0017-00000605");

    // The refused write left the bucket where it was.
    assert_eq!(read_id(&client, &bucket).await, id);

    delete_bucket(&client, &bucket).await;
}

/// The service is the one that judges the id: the SDK serializes whatever it is given, and an
/// id the account cannot use comes back as `ResourceGroupIdPreCheckError`.
#[tokio::test]
#[serial_test::serial]
async fn test_put_bucket_resource_group_rejects_an_unusable_id() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);

    create_bucket(&client, &bucket).await;
    let id = read_id(&client, &bucket).await;

    // Neither an invented id nor the documented stand-in for the default group survives the
    // precheck, so moving back means writing an id the read reported.
    for candidate in ["rg-not-exist", "rg-default-id"] {
        let err = client
            .put_bucket_resource_group(&PutBucketResourceGroupRequest {
                bucket: Some(bucket.clone()),
                bucket_resource_group_configuration: Some(BucketResourceGroupConfiguration {
                    resource_group_id: Some(candidate.to_string()),
                }),
                ..Default::default()
            })
            .await
            .expect_err("the service should refuse this id");
        let e = service_error(err.as_ref());
        assert_eq!(e.status_code(), 400);
        assert_eq!(e.error_code(), "ResourceGroupIdPreCheckError");
        assert_eq!(e.ec(), "0039-00000003");
    }

    // The refused writes left the bucket in the resource group it was in.
    assert_eq!(read_id(&client, &bucket).await, id);

    // The request layer requires the configuration, so no request reaches the service.
    let err = client
        .put_bucket_resource_group(&PutBucketResourceGroupRequest {
            bucket: Some(bucket.clone()),
            ..Default::default()
        })
        .await
        .expect_err("the configuration is required");
    assert!(
        err.to_string()
            .contains("bucket_resource_group_configuration"),
        "{err}"
    );

    delete_bucket(&client, &bucket).await;
}

/// The `resourceGroup` subresource only lands in the V1 canonicalized resource when the
/// signer whitelists it.
#[tokio::test]
#[serial_test::serial]
async fn test_bucket_resource_group_with_the_v1_signature() {
    let cfg = env_config_or_skip!();
    let client = make_client_with_version(
        &cfg,
        &cfg.access_key_id,
        &cfg.access_key_secret,
        SignatureVersion::V1,
    );
    let bucket = unique_bucket_name(&cfg.bucket_prefix);

    create_bucket(&client, &bucket).await;

    let id = read_id(&client, &bucket).await;
    put_id(&client, &bucket, &id).await;
    assert_eq!(read_id(&client, &bucket).await, id);

    delete_bucket(&client, &bucket).await;
}

/// The read reports the missing bucket, while the write is refused over the body before the
/// bucket is looked up: the same `MalformedXML` a live bucket gets for an unusable document,
/// only from the bucket-side EC.
#[tokio::test]
#[serial_test::serial]
async fn test_bucket_resource_group_not_exist() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);

    let err = client
        .get_bucket_resource_group(&GetBucketResourceGroupRequest {
            bucket: Some(bucket.clone()),
            ..Default::default()
        })
        .await
        .expect_err("the resource group of a missing bucket should not be readable");
    let e = service_error(err.as_ref());
    assert_eq!(e.status_code(), 404);
    assert_eq!(e.error_code(), "NoSuchBucket");

    let err = client
        .put_bucket_resource_group(&PutBucketResourceGroupRequest {
            bucket: Some(bucket),
            bucket_resource_group_configuration: Some(BucketResourceGroupConfiguration {
                resource_group_id: Some("rg-1".to_string()),
            }),
            ..Default::default()
        })
        .await
        .expect_err("the resource group of a missing bucket should not be writable");
    let e = service_error(err.as_ref());
    assert_eq!(e.status_code(), 400);
    assert_eq!(e.error_code(), "MalformedXML");
    assert_eq!(e.ec(), "0015-00000231");
}

#[tokio::test]
#[serial_test::serial]
async fn test_bucket_resource_group_invalid_credentials() {
    let cfg = env_config_or_skip!();
    let good_client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);

    create_bucket(&good_client, &bucket).await;
    let id = read_id(&good_client, &bucket).await;

    let bad_client = make_client(&cfg, "invalid-access-key-id", "invalid-access-key-secret");

    let err = bad_client
        .get_bucket_resource_group(&GetBucketResourceGroupRequest {
            bucket: Some(bucket.clone()),
            ..Default::default()
        })
        .await
        .expect_err("get_bucket_resource_group with invalid credentials should fail");
    let e = service_error(err.as_ref());
    assert_eq!(e.status_code(), 403);
    assert_eq!(e.error_code(), "InvalidAccessKeyId");

    let err = bad_client
        .put_bucket_resource_group(&PutBucketResourceGroupRequest {
            bucket: Some(bucket.clone()),
            bucket_resource_group_configuration: Some(BucketResourceGroupConfiguration {
                resource_group_id: Some(id.clone()),
            }),
            ..Default::default()
        })
        .await
        .expect_err("put_bucket_resource_group with invalid credentials should fail");
    let e = service_error(err.as_ref());
    assert_eq!(e.status_code(), 403);
    assert_eq!(e.error_code(), "InvalidAccessKeyId");

    // The refused write left the bucket where it was.
    assert_eq!(read_id(&good_client, &bucket).await, id);
    delete_bucket(&good_client, &bucket).await;
}

/// `PutBucket` takes the same setting through the `x-oss-resource-group-id` header, and the two
/// refusals it makes differ from the ones of `PutBucketResourceGroup`: an unusable id still fails
/// the precheck before the bucket exists, but an empty header value is a plain `InvalidArgument`
/// rather than the move back to the default group.
#[tokio::test]
#[serial_test::serial]
async fn test_put_bucket_with_a_resource_group_id() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);

    // The group a bucket of the account lands in is the default one, which is also the only id
    // this account can precheck successfully.
    let seed = unique_bucket_name(&cfg.bucket_prefix);
    create_bucket(&client, &seed).await;
    let id = read_id(&client, &seed).await;
    delete_bucket(&client, &seed).await;

    let bucket = unique_bucket_name(&cfg.bucket_prefix);
    let result = client
        .put_bucket(&PutBucketRequest {
            bucket: Some(bucket.clone()),
            resource_group_id: Some(id.clone()),
            ..Default::default()
        })
        .await
        .expect("put_bucket with the default resource group failed");
    assert_eq!(result.status(), 200);
    assert_eq!(read_id(&client, &bucket).await, id);
    delete_bucket(&client, &bucket).await;

    // Without the header the bucket joins that same group, which is why the setting has no
    // unsettable state to read back.
    let bucket = unique_bucket_name(&cfg.bucket_prefix);
    create_bucket(&client, &bucket).await;
    assert_eq!(read_id(&client, &bucket).await, id);
    delete_bucket(&client, &bucket).await;

    // The precheck happens before the bucket is created, so the refused creations leave nothing
    // behind.
    for candidate in ["rg-not-exist", "rg-default-id"] {
        let bucket = unique_bucket_name(&cfg.bucket_prefix);
        let err = client
            .put_bucket(&PutBucketRequest {
                bucket: Some(bucket.clone()),
                resource_group_id: Some(candidate.to_string()),
                ..Default::default()
            })
            .await
            .expect_err("put_bucket with an unusable resource group should fail");
        let e = service_error(err.as_ref());
        assert_eq!(e.status_code(), 400);
        assert_eq!(e.error_code(), "ResourceGroupIdPreCheckError");
        assert_eq!(e.ec(), "0039-00000003");
        assert!(
            !client
                .is_bucket_exist(&bucket)
                .await
                .expect("is_bucket_exist failed"),
            "{bucket} should not have been created"
        );
    }

    // An empty id is an argument the create path will not interpret, unlike the settings PUT
    // that reads it as a move back to the default group.
    let bucket = unique_bucket_name(&cfg.bucket_prefix);
    let err = client
        .put_bucket(&PutBucketRequest {
            bucket: Some(bucket.clone()),
            resource_group_id: Some(String::new()),
            ..Default::default()
        })
        .await
        .expect_err("put_bucket with an empty resource group should fail");
    let e = service_error(err.as_ref());
    assert_eq!(e.status_code(), 400);
    assert_eq!(e.error_code(), "InvalidArgument");
    assert_eq!(e.ec(), "0017-00000138");
    assert!(
        !client
            .is_bucket_exist(&bucket)
            .await
            .expect("is_bucket_exist failed"),
        "{bucket} should not have been created"
    );
}
