//! The two-phase release of an agentic bucket, as far as a test run can follow it: disabling
//! succeeds, and the delete that immediately follows is refused with
//! `AgenticBucketNotReady`. The reaper of a later run takes the bucket once the service
//! confirms it.

use crate::agentic::reap_disabled;
use crate::agentic_env_or_skip;
use crate::common::service_error;

use alibabacloud_oss_sdk_rust_v2::agentic::{
    AgenticBucketStatus, DeleteAgenticBucketRequest, PutAgenticBucketStatusRequest,
};

#[tokio::test]
#[serial_test::serial]
async fn test_disable_then_delete_is_not_ready() {
    let env = agentic_env_or_skip!();
    let client = env.client();
    let bucket = crate::agentic::create_bucket(&env).await;

    let result = client
        .put_agentic_bucket_status(&PutAgenticBucketStatusRequest {
            bucket: Some(bucket.clone()),
            agentic_bucket_status: Some(AgenticBucketStatus {
                status: Some("Disabled".to_string()),
            }),
            ..Default::default()
        })
        .await
        .expect("put_agentic_bucket_status failed");
    assert_eq!(result.status(), 200);

    let err = client
        .delete_agentic_bucket(&DeleteAgenticBucketRequest {
            bucket: Some(bucket.clone()),
            ..Default::default()
        })
        .await
        .expect_err("a bucket disabled moments ago is not releasable yet");
    let error = service_error(err.as_ref());
    assert!(
        error.status_code() == 409 || error.error_code() == "AgenticBucketNotReady",
        "expected AgenticBucketNotReady or 409, got code={} status={}",
        error.error_code(),
        error.status_code()
    );

    // The bucket of this test is already Disabled, and this reaper takes it once the
    // service is ready.
    reap_disabled(&env).await;
}
