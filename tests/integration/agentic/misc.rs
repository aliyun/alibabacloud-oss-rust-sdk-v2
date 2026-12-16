//! Path-style addressing over both agentic clients: the resolved name goes into the request
//! path instead of into the leftmost host label.
//!
//! An endpoint may refuse the second-level form; a scenario that hits the refusal reports
//! a skip and returns. The bucket space domain can refuse independently of the agentic
//! bucket domain, and each of its calls is guarded here too.
//!
//! The agentic bucket is the one this suite shares, and its space carries a name of its own,
//! apart from the name the bucket space case uses.

use crate::agentic::{AGENTIC_SUFFIX, is_second_level_domain_forbidden, rand_str};
use crate::agentic_env_or_skip;

use alibabacloud_oss_sdk_rust_v2::agentic::{GetAgenticBucketRequest, ListBucketSpacesRequest};
use alibabacloud_oss_sdk_rust_v2::models::{
    DeleteBucketRequest, DeleteObjectRequest, GetBucketAclRequest, GetObjectRequest,
    PutBucketRequest, PutObjectRequest,
};
use alibabacloud_oss_sdk_rust_v2::{BodyDataReader, RequestBody};

const PATH_STYLE_SKIP: &str =
    "skipped: path-style addressing is not allowed on this endpoint (SecondLevelDomainForbidden)";

/// Reports the skip. A space left here is emptied by the sweep of the next run.
fn skip_path_style() {
    eprintln!("{PATH_STYLE_SKIP}");
}

#[tokio::test]
#[serial_test::serial]
async fn test_path_style() {
    let env = agentic_env_or_skip!();
    let bucket = crate::agentic::shared_bucket(&env).await;
    // The space of this case, named apart from the one the bucket space case creates.
    let space = format!("{bucket}ps");
    let ps_client = env.client_path_style();

    // The probe is GetAgenticBucket: it carries the bucket, and its URL differs between
    // the two styles.
    let info = match ps_client
        .get_agentic_bucket(&GetAgenticBucketRequest {
            bucket: Some(bucket.clone()),
            ..Default::default()
        })
        .await
    {
        Ok(result) => {
            assert_eq!(result.status(), 200);
            result.agentic_bucket_info
        }
        Err(err) => {
            assert!(
                is_second_level_domain_forbidden(err.as_ref()),
                "get_agentic_bucket path-style failed: {err}"
            );
            skip_path_style();
            return;
        }
    };
    assert!(
        info.is_some(),
        "the path-style read should answer with the bucket"
    );

    // One space, created through the default client, shared by the checks below. Spaces an
    // earlier run left under this parent are emptied first.
    crate::agentic::reap_bucket_spaces(&env, &bucket).await;
    let space_client = env.space_client();
    let created = space_client
        .put_bucket(&PutBucketRequest {
            bucket: Some(space.clone()),
            agentic_bucket: Some(env.full_name(&bucket, AGENTIC_SUFFIX)),
            ..Default::default()
        })
        .await
        .expect("put_bucket of the bucket space failed");
    assert_eq!(created.status(), 200);

    let result = ps_client
        .list_bucket_spaces(&ListBucketSpacesRequest {
            bucket: Some(bucket.clone()),
            ..Default::default()
        })
        .await
        .expect("list_bucket_spaces path-style failed");
    assert_eq!(result.status(), 200);

    let ps_space_client = env.space_client_path_style();
    let key = format!("rust-sdk-test-object-{}", rand_str(6));
    let put = ps_space_client
        .put_object(&PutObjectRequest {
            bucket: Some(space.clone()),
            key: Some(key.clone()),
            body: Some(RequestBody::from_string("hello path-style".to_string())),
            ..Default::default()
        })
        .await;
    if let Err(err) = put {
        // The space stays for the reaper, which empties it before the parent goes.
        assert!(
            is_second_level_domain_forbidden(err.as_ref()),
            "put_object path-style on the space failed: {err}"
        );
        skip_path_style();
        return;
    }

    let mut result = ps_space_client
        .get_object(&GetObjectRequest {
            bucket: Some(space.clone()),
            key: Some(key.clone()),
            ..Default::default()
        })
        .await
        .expect("get_object path-style on the space failed");
    assert_eq!(result.status(), 200);
    assert_eq!(
        String::from_utf8_lossy(&result.get_all_data().await.expect("read body failed")),
        "hello path-style"
    );

    let result = ps_space_client
        .delete_object(&DeleteObjectRequest {
            bucket: Some(space.clone()),
            key: Some(key),
            ..Default::default()
        })
        .await
        .expect("delete_object path-style on the space failed");
    assert_eq!(result.status(), 204);

    let acl = ps_space_client
        .get_bucket_acl(&GetBucketAclRequest {
            bucket: Some(space.clone()),
            ..Default::default()
        })
        .await;
    if let Err(err) = acl {
        assert!(
            is_second_level_domain_forbidden(err.as_ref()),
            "get_bucket_acl path-style on the space failed: {err}"
        );
        skip_path_style();
        return;
    }
    assert_eq!(acl.expect("checked above").status(), 200);

    let result = space_client
        .delete_bucket(&DeleteBucketRequest {
            bucket: Some(space),
            ..Default::default()
        })
        .await
        .expect("delete_bucket of the bucket space failed");
    assert_eq!(result.status(), 204);
}
