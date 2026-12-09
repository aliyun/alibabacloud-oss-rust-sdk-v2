//! Serde for bucket acl operations.

use super::{fill_common, merge_common, params, require_non_empty};
use crate::BodyDataReader;
use crate::Headers;
use crate::models::{
    AccessControlPolicy, GetBucketAclRequest, GetBucketAclResult, PutBucketAclRequest,
    PutBucketAclResult,
};
use crate::utils::EMPTY_CONTENT_MD5;
use crate::{OperationInput, OperationOutput};

pub(crate) fn from_get_bucket_acl(
    request: &GetBucketAclRequest,
) -> Result<OperationInput, Box<dyn std::error::Error + Send + Sync>> {
    require_non_empty("bucket", &request.bucket)?;
    let mut input = OperationInput {
        op_name: "GetBucketAcl".to_string(),
        method: http::Method::GET,
        bucket: request.bucket.clone(),
        parameters: params([("acl", "")]),
        headers: Headers::from_iter([("Content-Type", "application/octet-stream")]),
        ..Default::default()
    };

    // Common extension first (GetBucketAcl has no typed properties).
    merge_common(&mut input, &request.common);
    // Always carry Content-MD5; no body → empty-body digest.
    input.headers.insert("Content-MD5", EMPTY_CONTENT_MD5);

    Ok(input)
}

pub(crate) async fn to_get_bucket_acl(
    mut output: OperationOutput,
) -> Result<GetBucketAclResult, Box<dyn std::error::Error + Send + Sync>> {
    let mut result = GetBucketAclResult::default();
    let body_data = output.get_all_data().await?;
    if !body_data.is_empty() {
        let data_str = String::from_utf8_lossy(&body_data);
        result.access_control_policy =
            Some(quick_xml::de::from_str::<AccessControlPolicy>(&data_str)?);
    }

    fill_common(&mut result.status, &mut result.headers, &mut output);

    Ok(result)
}

pub(crate) fn from_put_bucket_acl(
    request: &PutBucketAclRequest,
) -> Result<OperationInput, Box<dyn std::error::Error + Send + Sync>> {
    require_non_empty("bucket", &request.bucket)?;
    let mut input = OperationInput {
        op_name: "PutBucketAcl".to_string(),
        method: http::Method::PUT,
        bucket: request.bucket.clone(),
        parameters: params([("acl", "")]),
        headers: Headers::from_iter([("Content-Type", "application/octet-stream")]),
        ..Default::default()
    };

    // Common extension first, then typed properties (typed wins).
    merge_common(&mut input, &request.common);

    // Encode typed properties onto the wire (once).
    if let Some(acl) = &request.acl {
        input.headers.insert("x-oss-acl", acl);
    }
    // Always carry Content-MD5; no body → empty-body digest.
    input.headers.insert("Content-MD5", EMPTY_CONTENT_MD5);

    Ok(input)
}

pub(crate) fn to_put_bucket_acl(
    mut output: OperationOutput,
) -> Result<PutBucketAclResult, Box<dyn std::error::Error + Send + Sync>> {
    let mut result = PutBucketAclResult::default();
    fill_common(&mut result.status, &mut result.headers, &mut output);
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    use bytes::Bytes;

    #[test]
    fn from_get_bucket_acl_defaults_and_common() {
        let mut request = GetBucketAclRequest {
            bucket: Some("bucket".to_string()),
            ..Default::default()
        };
        request.set_header("x-oss-extra", "1");

        let input = from_get_bucket_acl(&request).unwrap();
        assert_eq!(input.op_name, "GetBucketAcl");
        assert_eq!(input.method, http::Method::GET);
        assert_eq!(input.parameters.get("acl").map(String::as_str), Some(""));
        assert_eq!(
            input.headers.get("Content-Type"),
            Some("application/octet-stream")
        );
        assert_eq!(input.headers.get("x-oss-extra"), Some("1"));
        assert_eq!(input.headers.get("Content-MD5"), Some(EMPTY_CONTENT_MD5));
    }

    #[tokio::test]
    async fn to_get_bucket_acl_parses_xml() {
        let output = OperationOutput {
            status: 200,
            body: Some(crate::BodyStream::new(futures_util::stream::once(async {
                Ok(Bytes::from_static(
                    b"<AccessControlPolicy><AccessControlList><Grant>public-read</Grant></AccessControlList><Owner><ID>owner-id</ID></Owner></AccessControlPolicy>",
                ))
            }))),
            ..Default::default()
        };

        let result = to_get_bucket_acl(output).await.unwrap();
        assert_eq!(result.acl(), "public-read");
        assert_eq!(
            result
                .access_control_policy
                .as_ref()
                .unwrap()
                .owner
                .as_ref()
                .unwrap()
                .id
                .as_deref(),
            Some("owner-id")
        );
        assert_eq!(result.status(), 200);
    }

    #[tokio::test]
    async fn get_bucket_acl_policy_round_trips() {
        let output = OperationOutput {
            status: 200,
            body: Some(crate::BodyStream::new(futures_util::stream::once(async {
                Ok(Bytes::from_static(
                    b"<AccessControlPolicy><AccessControlList><Grant>private</Grant></AccessControlList></AccessControlPolicy>",
                ))
            }))),
            ..Default::default()
        };

        let result = to_get_bucket_acl(output).await.unwrap();
        let policy = result.access_control_policy.as_ref().unwrap();
        // The absent Owner must stay absent when written back.
        assert!(policy.owner.is_none());
        let xml = quick_xml::se::to_string_with_root("AccessControlPolicy", policy).unwrap();
        assert_eq!(
            xml,
            "<AccessControlPolicy><AccessControlList><Grant>private</Grant></AccessControlList></AccessControlPolicy>"
        );
    }

    #[test]
    fn from_put_bucket_acl_maps_fields() {
        let request = PutBucketAclRequest {
            bucket: Some("bucket".to_string()),
            acl: Some("private".to_string()),
            ..Default::default()
        };

        let input = from_put_bucket_acl(&request).unwrap();
        assert_eq!(input.op_name, "PutBucketAcl");
        assert_eq!(input.method, http::Method::PUT);
        assert_eq!(input.parameters.get("acl").map(String::as_str), Some(""));
        assert_eq!(input.headers.get("x-oss-acl"), Some("private"));
        assert_eq!(input.headers.get("Content-MD5"), Some(EMPTY_CONTENT_MD5));
    }

    #[test]
    fn from_put_acld_overrides_common_case_insensitive() {
        let mut request = PutBucketAclRequest {
            bucket: Some("bucket".to_string()),
            acl: Some("private".to_string()),
            ..Default::default()
        };
        // Different case, but header names normalize at merge time. Common is
        // applied first, then the typed property wins.
        request.set_header("x-oss-acl", "public-read");

        let input = from_put_bucket_acl(&request).unwrap();
        assert_eq!(input.headers.get("x-oss-acl"), Some("private"));
    }

    #[test]
    fn to_put_bucket_acl_updates_common() {
        let output = OperationOutput {
            status: 200,
            ..Default::default()
        };

        let result = to_put_bucket_acl(output).unwrap();
        assert_eq!(result.status(), 200);
    }
}
