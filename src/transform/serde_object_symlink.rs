//! Serde for object symlink operations.

use super::{fill_common, merge_common, merge_metadata, params, require_non_empty};
use crate::Headers;
use crate::models::{GetSymlinkRequest, GetSymlinkResult, PutSymlinkRequest, PutSymlinkResult};
use crate::utils::EMPTY_CONTENT_MD5;
use crate::{OperationInput, OperationOutput};

pub(crate) fn from_put_symlink(
    request: &PutSymlinkRequest,
) -> Result<OperationInput, Box<dyn std::error::Error + Send + Sync>> {
    require_non_empty("bucket", &request.bucket)?;
    require_non_empty("key", &request.key)?;
    require_non_empty("symlink_target", &request.symlink_target)?;
    let mut input = OperationInput {
        op_name: "PutSymlink".to_string(),
        method: http::Method::PUT,
        bucket: request.bucket.clone(),
        key: request.key.clone(),
        parameters: params([("symlink", "")]),
        headers: Headers::from_iter([("Content-Type", "application/xml")]),
        ..Default::default()
    };

    // Common extension first, then typed properties (typed wins).
    merge_common(&mut input, &request.common);

    // Encode typed properties onto the wire (once). The target is written
    // verbatim, like every other SDK: the caller states it in the form the
    // service expects.
    if let Some(v) = &request.symlink_target {
        input.headers.insert("x-oss-symlink-target", v);
    }
    if let Some(v) = &request.forbid_overwrite {
        input.headers.insert("x-oss-forbid-overwrite", v);
    }
    if let Some(v) = &request.object_acl {
        input.headers.insert("x-oss-object-acl", v);
    }
    if let Some(v) = &request.storage_class {
        input.headers.insert("x-oss-storage-class", v);
    }
    merge_metadata(&mut input, &request.metadata);
    // Always carry Content-MD5; no body → empty-body digest.
    input.headers.insert("Content-MD5", EMPTY_CONTENT_MD5);

    Ok(input)
}

pub(crate) fn to_put_symlink(
    mut output: OperationOutput,
) -> Result<PutSymlinkResult, Box<dyn std::error::Error + Send + Sync>> {
    let mut result = PutSymlinkResult::default();
    fill_common(&mut result.status, &mut result.headers, &mut output);
    Ok(result)
}

pub(crate) fn from_get_symlink(
    request: &GetSymlinkRequest,
) -> Result<OperationInput, Box<dyn std::error::Error + Send + Sync>> {
    require_non_empty("bucket", &request.bucket)?;
    require_non_empty("key", &request.key)?;
    let mut input = OperationInput {
        op_name: "GetSymlink".to_string(),
        method: http::Method::GET,
        bucket: request.bucket.clone(),
        key: request.key.clone(),
        parameters: params([("symlink", "")]),
        headers: Headers::from_iter([("Content-Type", "application/xml")]),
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

pub(crate) fn to_get_symlink(
    mut output: OperationOutput,
) -> Result<GetSymlinkResult, Box<dyn std::error::Error + Send + Sync>> {
    let mut result = GetSymlinkResult::default();
    fill_common(&mut result.status, &mut result.headers, &mut output);
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    fn output_with_headers<const N: usize>(pairs: [(&str, &str); N]) -> OperationOutput {
        OperationOutput {
            status: 200,
            headers: Headers::from_iter(pairs),
            ..Default::default()
        }
    }

    // ===== put_symlink =====

    #[test]
    fn from_put_symlink_maps_all_fields() {
        let request = PutSymlinkRequest {
            bucket: Some("bucket".to_string()),
            key: Some("key".to_string()),
            symlink_target: Some("target".to_string()),
            forbid_overwrite: Some("true".to_string()),
            object_acl: Some("private".to_string()),
            storage_class: Some("IA".to_string()),
            metadata: HashMap::from([("author".to_string(), "alice".to_string())]),
            ..Default::default()
        };

        let input = from_put_symlink(&request).unwrap();
        assert_eq!(input.op_name, "PutSymlink");
        assert_eq!(input.method, http::Method::PUT);
        assert_eq!(input.bucket.as_deref(), Some("bucket"));
        assert_eq!(input.key.as_deref(), Some("key"));
        assert_eq!(
            input.parameters.get("symlink").map(String::as_str),
            Some("")
        );
        assert_eq!(input.headers.get("x-oss-symlink-target"), Some("target"));
        assert_eq!(input.headers.get("x-oss-forbid-overwrite"), Some("true"));
        assert_eq!(input.headers.get("x-oss-object-acl"), Some("private"));
        assert_eq!(input.headers.get("x-oss-storage-class"), Some("IA"));
        assert_eq!(input.headers.get("x-oss-meta-author"), Some("alice"));
        assert_eq!(input.headers.get("Content-Type"), Some("application/xml"));
        assert_eq!(input.headers.get("Content-MD5"), Some(EMPTY_CONTENT_MD5));
        assert!(input.body.is_none());
    }

    #[test]
    fn from_put_symlink_requires_target() {
        let request = PutSymlinkRequest {
            bucket: Some("bucket".to_string()),
            key: Some("key".to_string()),
            ..Default::default()
        };
        let err = from_put_symlink(&request).unwrap_err();
        assert!(err.to_string().contains("symlink_target"));
    }

    #[test]
    fn from_put_symlink_typed_overrides_common_case_insensitive() {
        let mut request = PutSymlinkRequest {
            bucket: Some("bucket".to_string()),
            key: Some("key".to_string()),
            symlink_target: Some("target".to_string()),
            object_acl: Some("private".to_string()),
            ..Default::default()
        };
        request.set_header("X-Oss-Object-Acl", "public-read");

        let input = from_put_symlink(&request).unwrap();
        assert_eq!(input.headers.get("x-oss-object-acl"), Some("private"));
    }

    #[test]
    fn to_put_symlink_reads_headers() {
        let output = output_with_headers([("x-oss-version-id", "version-1")]);
        let result = to_put_symlink(output).unwrap();
        assert_eq!(result.status(), 200);
        assert_eq!(result.version_id(), "version-1");
    }

    // ===== get_symlink =====

    #[test]
    fn from_get_symlink_maps_fields() {
        let request = GetSymlinkRequest {
            bucket: Some("bucket".to_string()),
            key: Some("key".to_string()),
            version_id: Some("version-1".to_string()),
            ..Default::default()
        };

        let input = from_get_symlink(&request).unwrap();
        assert_eq!(input.op_name, "GetSymlink");
        assert_eq!(input.method, http::Method::GET);
        assert_eq!(
            input.parameters.get("symlink").map(String::as_str),
            Some("")
        );
        assert_eq!(
            input.parameters.get("versionId").map(String::as_str),
            Some("version-1")
        );
        assert_eq!(input.headers.get("Content-Type"), Some("application/xml"));
        assert_eq!(input.headers.get("Content-MD5"), Some(EMPTY_CONTENT_MD5));
    }

    #[test]
    fn from_get_symlink_requires_bucket_and_key() {
        let err = from_get_symlink(&GetSymlinkRequest::default())
            .expect_err("bucket is required")
            .to_string();
        assert!(err.contains("bucket"), "{err}");

        let request = GetSymlinkRequest {
            bucket: Some("bucket".to_string()),
            ..Default::default()
        };
        let err = from_get_symlink(&request)
            .expect_err("key is required")
            .to_string();
        assert!(err.contains("key"), "{err}");
    }

    #[test]
    fn to_get_symlink_reads_headers() {
        let output = output_with_headers([
            ("x-oss-symlink-target", "dir%2Ftarget.txt"),
            ("x-oss-version-id", "version-1"),
            ("ETag", "\"etag\""),
        ]);
        let result = to_get_symlink(output).unwrap();
        assert_eq!(result.status(), 200);
        // The service encodes the target, and the accessor hands the header back
        // verbatim rather than decoding it.
        assert_eq!(result.symlink_target(), "dir%2Ftarget.txt");
        assert_eq!(
            result.headers().get("x-oss-symlink-target"),
            Some("dir%2Ftarget.txt")
        );
        assert_eq!(result.version_id(), "version-1");
        assert_eq!(result.etag(), "\"etag\"");
    }

    #[test]
    fn to_get_symlink_absent_headers() {
        let result = to_get_symlink(OperationOutput::default()).unwrap();
        assert_eq!(result.symlink_target(), "");
        assert_eq!(result.version_id(), "");
        assert_eq!(result.etag(), "");
    }
}
