//! Serde for object acl operations.

use super::{fill_common, merge_common, params, require_non_empty};
use crate::BodyDataReader;
use crate::Headers;
use crate::models::{
    AccessControlPolicy, GetObjectAclRequest, GetObjectAclResult, PutObjectAclRequest,
    PutObjectAclResult,
};
use crate::utils::EMPTY_CONTENT_MD5;
use crate::{OperationInput, OperationOutput};

pub(crate) fn from_get_object_acl(
    request: &GetObjectAclRequest,
) -> Result<OperationInput, Box<dyn std::error::Error + Send + Sync>> {
    require_non_empty("bucket", &request.bucket)?;
    require_non_empty("key", &request.key)?;
    let mut input = OperationInput {
        op_name: "GetObjectAcl".to_string(),
        method: http::Method::GET,
        bucket: request.bucket.clone(),
        key: request.key.clone(),
        parameters: params([("acl", "")]),
        headers: Headers::from_iter([("Content-Type", "application/octet-stream")]),
        ..Default::default()
    };

    // Common extension first, then typed properties (typed wins).
    merge_common(&mut input, &request.common);

    // Encode typed properties onto the wire (once).
    if let Some(v) = &request.version_id {
        input.parameters.insert("versionId".to_string(), v.clone());
    }
    // Always carry Content-MD5; no body → empty-body digest.
    input.headers.insert("Content-MD5", EMPTY_CONTENT_MD5);

    Ok(input)
}

pub(crate) async fn to_get_object_acl(
    mut output: OperationOutput,
) -> Result<GetObjectAclResult, Box<dyn std::error::Error + Send + Sync>> {
    let mut result = GetObjectAclResult::default();
    let body_data = output.get_all_data().await?;
    if !body_data.is_empty() {
        let data_str = String::from_utf8_lossy(&body_data);
        result.access_control_policy =
            Some(quick_xml::de::from_str::<AccessControlPolicy>(&data_str)?);
    }

    fill_common(&mut result.status, &mut result.headers, &mut output);

    Ok(result)
}

pub(crate) fn from_put_object_acl(
    request: &PutObjectAclRequest,
) -> Result<OperationInput, Box<dyn std::error::Error + Send + Sync>> {
    require_non_empty("bucket", &request.bucket)?;
    require_non_empty("key", &request.key)?;
    let mut input = OperationInput {
        op_name: "PutObjectAcl".to_string(),
        method: http::Method::PUT,
        bucket: request.bucket.clone(),
        key: request.key.clone(),
        parameters: params([("acl", "")]),
        headers: Headers::from_iter([("Content-Type", "application/octet-stream")]),
        ..Default::default()
    };

    // Common extension first, then typed properties (typed wins).
    merge_common(&mut input, &request.common);

    // Encode typed properties onto the wire (once).
    if let Some(v) = &request.object_acl {
        input.headers.insert("x-oss-object-acl", v);
    }
    if let Some(v) = &request.version_id {
        input.parameters.insert("versionId".to_string(), v.clone());
    }
    // Always carry Content-MD5; no body → empty-body digest.
    input.headers.insert("Content-MD5", EMPTY_CONTENT_MD5);

    Ok(input)
}

pub(crate) fn to_put_object_acl(
    mut output: OperationOutput,
) -> Result<PutObjectAclResult, Box<dyn std::error::Error + Send + Sync>> {
    let mut result = PutObjectAclResult::default();
    fill_common(&mut result.status, &mut result.headers, &mut output);
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    use bytes::Bytes;

    fn output_with_body(body: &'static str) -> OperationOutput {
        OperationOutput {
            status: 200,
            body: Some(crate::BodyStream::new(futures_util::stream::once(
                async move { Ok(Bytes::from(body)) },
            ))),
            ..Default::default()
        }
    }

    #[test]
    fn from_get_object_acl_maps_fields() {
        let request = GetObjectAclRequest {
            bucket: Some("bucket".to_string()),
            key: Some("key".to_string()),
            version_id: Some("version-1".to_string()),
            ..Default::default()
        };

        let input = from_get_object_acl(&request).unwrap();
        assert_eq!(input.op_name, "GetObjectAcl");
        assert_eq!(input.method, http::Method::GET);
        assert_eq!(input.parameters.get("acl").map(String::as_str), Some(""));
        assert_eq!(
            input.parameters.get("versionId").map(String::as_str),
            Some("version-1")
        );
        assert_eq!(input.headers.get("Content-MD5"), Some(EMPTY_CONTENT_MD5));
    }

    #[tokio::test]
    async fn to_get_object_acl_parses_xml_and_headers() {
        let mut output = output_with_body(
            "<AccessControlPolicy><AccessControlList><Grant>private</Grant></AccessControlList><Owner><ID>owner-id</ID><DisplayName>owner-name</DisplayName></Owner></AccessControlPolicy>",
        );
        output.headers.insert("x-oss-version-id", "version-1");

        let result = to_get_object_acl(output).await.unwrap();
        assert_eq!(result.acl(), "private");
        let owner = result
            .access_control_policy
            .as_ref()
            .unwrap()
            .owner
            .as_ref()
            .unwrap();
        assert_eq!(owner.id.as_deref(), Some("owner-id"));
        assert_eq!(owner.display_name.as_deref(), Some("owner-name"));
        assert_eq!(result.version_id(), "version-1");
        assert_eq!(result.status(), 200);
    }

    #[tokio::test]
    async fn to_get_object_acl_empty_body_has_no_policy() {
        let output = output_with_body("");

        let result = to_get_object_acl(output).await.unwrap();
        assert!(result.access_control_policy.is_none());
        assert_eq!(result.acl(), "");
        assert_eq!(result.version_id(), "");
    }

    #[test]
    fn from_put_object_acl_maps_fields() {
        let request = PutObjectAclRequest {
            bucket: Some("bucket".to_string()),
            key: Some("key".to_string()),
            object_acl: Some("public-read".to_string()),
            version_id: Some("version-1".to_string()),
            ..Default::default()
        };

        let input = from_put_object_acl(&request).unwrap();
        assert_eq!(input.op_name, "PutObjectAcl");
        assert_eq!(input.method, http::Method::PUT);
        assert_eq!(input.parameters.get("acl").map(String::as_str), Some(""));
        assert_eq!(input.headers.get("x-oss-object-acl"), Some("public-read"));
        assert_eq!(
            input.parameters.get("versionId").map(String::as_str),
            Some("version-1")
        );
        assert_eq!(input.headers.get("Content-MD5"), Some(EMPTY_CONTENT_MD5));
    }

    #[test]
    fn from_put_object_acl_typed_overrides_common_case_insensitive() {
        let mut request = PutObjectAclRequest {
            bucket: Some("bucket".to_string()),
            key: Some("key".to_string()),
            object_acl: Some("private".to_string()),
            ..Default::default()
        };
        // Different case, but header names normalize at merge time. Common is
        // applied first, then the typed property wins.
        request.set_header("x-oss-object-acl", "public-read");

        let input = from_put_object_acl(&request).unwrap();
        assert_eq!(input.headers.get("x-oss-object-acl"), Some("private"));
    }

    #[test]
    fn to_put_object_acl_reads_headers() {
        let output = OperationOutput {
            status: 200,
            headers: Headers::from_iter([("x-oss-version-id", "version-1")]),
            ..Default::default()
        };

        let result = to_put_object_acl(output).unwrap();
        assert_eq!(result.version_id(), "version-1");
        assert_eq!(result.status(), 200);
    }
}
