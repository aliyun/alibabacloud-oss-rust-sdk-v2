# Tests

Tests are organized as offline unit tests under `unit/` and integration tests
against a real OSS endpoint under `integration/`. Pure unit tests for internal
components also live inline in `oss/src` (`#[cfg(test)]` modules), following
Rust convention.

## Directory Structure

| Directory | Description |
|-----------|-------------|
| [unit/](unit/) | Offline unit tests: API models, derive macros (`derive_models`), constants, credential providers, errors, logging, retry, signer |
| [integration/](integration/) | Integration tests against a real OSS endpoint, one file per API group |

Nested targets are registered explicitly in `oss/Cargo.toml`
(`autotests = false` + `[[test]]` entries). The `api_model` crate is a pure
leaf crate (syn + quote); its derive-macro tests live here in
`unit/derive_models.rs` because the generated code references
`OperationOutput` from the SDK.

## Unit Tests

```bash
cargo test --lib                     # inline unit tests in oss/src
cargo test --test unit_signer        # a specific unit test target
cargo test --workspace               # everything (integration tests skip without env)
```

## Integration Tests

Configuration comes from environment variables:

```bash
export OSS_TEST_ENDPOINT=<endpoint>          # e.g. oss-cn-hangzhou.aliyuncs.com
export OSS_TEST_REGION=<region>              # e.g. cn-hangzhou
export OSS_TEST_ACCESS_KEY_ID=<ak>
export OSS_TEST_ACCESS_KEY_SECRET=<sk>
export OSS_TEST_BUCKET_PREFIX=<prefix>       # unique bucket name prefix
```

When these variables are absent, each test prints a skip notice and returns.

Conventions:

- Every test creates its own bucket from `OSS_TEST_BUCKET_PREFIX`, runs against
  it, and deletes it afterwards.
- Tests assert actual response content (status, headers, body, error
  code/message), not just non-empty results.
- Scenarios cover: normal case, invalid input, resource not exist, invalid
  credentials.
- Some test accounts forbid public bucket/object ACLs; ACL tests accept either
  success or `403 AccessDenied`.

| Target | Covers |
|--------|--------|
| `integration_client` | Client lifecycle: normal flow, invalid input, missing resources, invalid credentials |
| `integration_bucket_basic` | CreateBucket, GetBucketInfo, DeleteBucket |
| `integration_bucket_acl` | PutBucketAcl, GetBucketAcl |
| `integration_bucket_objects` | ListObjectsV2: prefix, delimiter, pagination |
| `integration_object_basic` | PutObject (text/bytes/empty/stream/headers), GetObject (full/range/streaming), HeadObject, DeleteObject, DeleteMultipleObjects |
| `integration_object_acl` | PutObjectAcl, GetObjectAcl |
| `integration_object_meta` | GetObjectMeta, HeadObject metadata |
| `integration_object_copy` | CopyObject: basic, metadata REPLACE, forbid-overwrite, missing source |
| `integration_object_multipart` | Initiate/UploadPart/UploadPartCopy/ListParts/Complete/Abort/ListMultipartUploads |
| `integration_service_basic` | ListBuckets |
| `integration_invoke_operation` | Raw OperationInput/OperationOutput path |

```bash
cargo test --test integration_object_basic
cargo test --workspace               # full suite with env configured
```