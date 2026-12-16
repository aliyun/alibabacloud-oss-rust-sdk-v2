//! A bucket space of an agentic bucket: the listing on the parent, the bucket and object
//! interfaces through the space client, and the name builder that lets a plain client reach
//! the same space.
//!
//! Creating the space is the one step that needs the parent's full physical name: a
//! `PutBucket` addresses the space by its own short name and names the parent in the
//! `x-oss-agentic-bucket` header.

use crate::agentic::{AGENTIC_SUFFIX, SPACE_SUFFIX};
use crate::agentic_env_or_skip;
use crate::common::service_error;

use alibabacloud_oss_sdk_rust_v2::agentic::ListBucketSpacesRequest;
use alibabacloud_oss_sdk_rust_v2::models::{
    DeleteBucketRequest, DeleteObjectRequest, GetBucketAclRequest, GetBucketInfoRequest,
    GetObjectRequest, PutBucketAclRequest, PutBucketRequest, PutObjectRequest,
};
use alibabacloud_oss_sdk_rust_v2::{BodyDataReader, RequestBody};

#[tokio::test]
#[serial_test::serial]
async fn test_bucket_space() {
    let env = agentic_env_or_skip!();
    let client = env.client();
    let bucket = crate::agentic::shared_bucket(&env).await;
    let space_client = env.space_client();

    // The space shares the short name of its parent and resolves with the other suffix. The
    // spaces a run that stopped before its teardown left are emptied first.
    crate::agentic::reap_bucket_spaces(&env, &bucket).await;
    let created = space_client
        .put_bucket(&PutBucketRequest {
            bucket: Some(bucket.clone()),
            agentic_bucket: Some(env.full_name(&bucket, AGENTIC_SUFFIX)),
            ..Default::default()
        })
        .await
        .expect("put_bucket of a bucket space failed");
    assert_eq!(created.status(), 200);

    let listed = client
        .list_bucket_spaces(&ListBucketSpacesRequest {
            bucket: Some(bucket.clone()),
            ..Default::default()
        })
        .await
        .expect("list_bucket_spaces failed");
    assert_eq!(listed.status(), 200);
    assert!(
        listed.bucket_spaces().iter().any(|space| space
            .name
            .as_deref()
            .is_some_and(|name| name.contains(&bucket))),
        "the created space should show up in the listing"
    );

    // Bucket interfaces on the space.
    let result = space_client
        .put_bucket_acl(&PutBucketAclRequest {
            bucket: Some(bucket.clone()),
            acl: Some("private".to_string()),
            ..Default::default()
        })
        .await
        .expect("put_bucket_acl on the space failed");
    assert_eq!(result.status(), 200);

    let result = space_client
        .get_bucket_acl(&GetBucketAclRequest {
            bucket: Some(bucket.clone()),
            ..Default::default()
        })
        .await
        .expect("get_bucket_acl on the space failed");
    assert_eq!(result.status(), 200);
    assert_eq!(result.acl(), "private");

    // Object interfaces on the space.
    let key = format!("rust-sdk-test-object-{}", crate::agentic::rand_str(6));
    let result = space_client
        .put_object(&PutObjectRequest {
            bucket: Some(bucket.clone()),
            key: Some(key.clone()),
            body: Some(RequestBody::from_string("hello world".to_string())),
            ..Default::default()
        })
        .await
        .expect("put_object on the space failed");
    assert_eq!(result.status(), 200);

    let mut result = space_client
        .get_object(&GetObjectRequest {
            bucket: Some(bucket.clone()),
            key: Some(key.clone()),
            ..Default::default()
        })
        .await
        .expect("get_object on the space failed");
    assert_eq!(result.status(), 200);
    assert_eq!(
        String::from_utf8_lossy(&result.get_all_data().await.expect("read body failed")),
        "hello world"
    );

    let result = space_client
        .delete_object(&DeleteObjectRequest {
            bucket: Some(bucket.clone()),
            key: Some(key),
            ..Default::default()
        })
        .await
        .expect("delete_object on the space failed");
    assert_eq!(result.status(), 204);

    // The same space through a plain client, addressed by the full name a helper builds.
    let helper = env.space_helper();
    let full_name = helper.to_bucket_name(&bucket);
    assert_eq!(full_name, env.full_name(&bucket, SPACE_SUFFIX));

    let plain = env.plain_client();
    let result = plain
        .get_bucket_info(&GetBucketInfoRequest {
            bucket: Some(full_name.clone()),
            ..Default::default()
        })
        .await
        .expect("get_bucket_info on the full space name failed");
    assert_eq!(result.status(), 200);

    let key = format!("rust-sdk-test-object-{}", crate::agentic::rand_str(6));
    let result = plain
        .put_object(&PutObjectRequest {
            bucket: Some(full_name.clone()),
            key: Some(key.clone()),
            body: Some(RequestBody::from_string("hello helper".to_string())),
            ..Default::default()
        })
        .await
        .expect("put_object through the helper name failed");
    assert_eq!(result.status(), 200);

    let mut result = plain
        .get_object(&GetObjectRequest {
            bucket: Some(full_name.clone()),
            key: Some(key.clone()),
            ..Default::default()
        })
        .await
        .expect("get_object through the helper name failed");
    assert_eq!(
        String::from_utf8_lossy(&result.get_all_data().await.expect("read body failed")),
        "hello helper"
    );

    let result = plain
        .delete_object(&DeleteObjectRequest {
            bucket: Some(full_name.clone()),
            key: Some(key),
            ..Default::default()
        })
        .await
        .expect("delete_object through the helper name failed");
    assert_eq!(result.status(), 204);

    // The space goes first; the parent is released only once its spaces are empty.
    let result = space_client
        .delete_bucket(&DeleteBucketRequest {
            bucket: Some(bucket.clone()),
            ..Default::default()
        })
        .await
        .expect("delete_bucket of the space failed");
    assert_eq!(result.status(), 204);

    // A space that is gone is reported as a missing bucket, not as a name the client cannot
    // expand.
    let err = space_client
        .get_bucket_acl(&GetBucketAclRequest {
            bucket: Some(bucket),
            ..Default::default()
        })
        .await
        .expect_err("the deleted space should not read");
    assert_eq!(service_error(err.as_ref()).status_code(), 404);
}
