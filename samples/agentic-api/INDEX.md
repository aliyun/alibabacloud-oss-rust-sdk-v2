# Agentic API Samples

One sample per agentic API, each a binary under `src/bin/` of the
`oss-samples-agentic-api` crate. See [../INDEX.md](../INDEX.md) for the shared
configuration and credentials.

Run a sample from this directory with
`cargo run --bin <sample> -- <arguments>`, for example
`cargo run --bin create_agentic_bucket -- --region cn-hangzhou --account-id 1234567890123456 --bucket my-ab`.

## Naming

An agentic bucket is addressed by its short name. The client expands that name into
`{bucket}-{account-id}-{region}-{suffix}` — `ab-apsr` for the agentic bucket, `bs-apsr`
for one of its bucket spaces — and signs the expanded name. Every sample here takes
`--account-id` next to `--region`. A bucket space shares the short name of its parent and
resolves with the other suffix.

`--bucket` is always the short name, never the physical one. The two exceptions
are documented in the rows below.

## Agentic Bucket

These samples drive `AgenticBucketClient`, whose operations are the agentic counterparts
of the bucket APIs in [../api/INDEX.md](../api/INDEX.md). Sample-specific flags follow the
API name.

| Sample | API |
|--------|-----|
| [create_agentic_bucket.rs](src/bin/create_agentic_bucket.rs) | CreateAgenticBucket (`--storage-class`, `--redundancy-type`) |
| [get_agentic_bucket.rs](src/bin/get_agentic_bucket.rs) | GetAgenticBucket |
| [delete_agentic_bucket.rs](src/bin/delete_agentic_bucket.rs) | DeleteAgenticBucket |
| [list_agentic_buckets.rs](src/bin/list_agentic_buckets.rs) | ListAgenticBuckets (`--max-keys`, `--continuation-token`) |
| [list_agentic_buckets_paginator.rs](src/bin/list_agentic_buckets_paginator.rs) | ListAgenticBuckets through its paginator (`--page-size`) |
| [put_agentic_bucket_status.rs](src/bin/put_agentic_bucket_status.rs) | PutAgenticBucketStatus (`--status`) |
| [put_agentic_bucket_acl.rs](src/bin/put_agentic_bucket_acl.rs) | PutAgenticBucketAcl (`--acl`) |
| [get_agentic_bucket_acl.rs](src/bin/get_agentic_bucket_acl.rs) | GetAgenticBucketAcl |
| [put_agentic_bucket_encryption.rs](src/bin/put_agentic_bucket_encryption.rs) | PutAgenticBucketEncryption (`--algorithm`, `--kms-key-id`, `--kms-data-encryption`) |
| [get_agentic_bucket_encryption.rs](src/bin/get_agentic_bucket_encryption.rs) | GetAgenticBucketEncryption |
| [delete_agentic_bucket_encryption.rs](src/bin/delete_agentic_bucket_encryption.rs) | DeleteAgenticBucketEncryption |
| [put_agentic_bucket_versioning.rs](src/bin/put_agentic_bucket_versioning.rs) | PutAgenticBucketVersioning (`--status`) |
| [get_agentic_bucket_versioning.rs](src/bin/get_agentic_bucket_versioning.rs) | GetAgenticBucketVersioning |
| [put_agentic_bucket_public_access_block.rs](src/bin/put_agentic_bucket_public_access_block.rs) | PutAgenticBucketPublicAccessBlock (`--block`) |
| [get_agentic_bucket_public_access_block.rs](src/bin/get_agentic_bucket_public_access_block.rs) | GetAgenticBucketPublicAccessBlock |
| [delete_agentic_bucket_public_access_block.rs](src/bin/delete_agentic_bucket_public_access_block.rs) | DeleteAgenticBucketPublicAccessBlock |
| [put_agentic_bucket_policy.rs](src/bin/put_agentic_bucket_policy.rs) | PutAgenticBucketPolicy (`--policy`) |
| [get_agentic_bucket_policy.rs](src/bin/get_agentic_bucket_policy.rs) | GetAgenticBucketPolicy |
| [delete_agentic_bucket_policy.rs](src/bin/delete_agentic_bucket_policy.rs) | DeleteAgenticBucketPolicy |
| [put_agentic_bucket_storage_quota.rs](src/bin/put_agentic_bucket_storage_quota.rs) | PutAgenticBucketStorageQuota (`--quota`, `--mode`) |
| [get_agentic_bucket_storage_quota.rs](src/bin/get_agentic_bucket_storage_quota.rs) | GetAgenticBucketStorageQuota |
| [delete_agentic_bucket_storage_quota.rs](src/bin/delete_agentic_bucket_storage_quota.rs) | DeleteAgenticBucketStorageQuota |
| [list_bucket_spaces.rs](src/bin/list_bucket_spaces.rs) | ListBucketSpaces (`--prefix`, `--max-keys`, `--continuation-token`) |
| [list_bucket_spaces_paginator.rs](src/bin/list_bucket_spaces_paginator.rs) | ListBucketSpaces through its paginator (`--prefix`, `--page-size`) |
| [invoke_operation.rs](src/bin/invoke_operation.rs) | InvokeOperation (raw OperationInput) |

An agentic bucket is released in two steps: `put_agentic_bucket_status --status Disabled`
first, then `delete_agentic_bucket` once the service has finished the transition — a delete
immediately after a disable is refused as not ready.

## Bucket Space

A bucket space is reached through `new_bucket_space_client()`, an ordinary client that
resolves every bucket it is given with the `bs-apsr` suffix. The bucket interfaces are the
ones in [../api/INDEX.md](../api/INDEX.md), and the object ones are too; a few of each are
sampled here. `--bucket` stays the short space name.

| Sample | API |
|--------|-----|
| [bucket_space_put_bucket.rs](src/bin/bucket_space_put_bucket.rs) | PutBucket of a bucket space (`--agentic-bucket`, the short name of the parent) |
| [bucket_space_get_bucket_info.rs](src/bin/bucket_space_get_bucket_info.rs) | GetBucketInfo |
| [bucket_space_put_bucket_acl.rs](src/bin/bucket_space_put_bucket_acl.rs) | PutBucketAcl (`--acl`) |
| [bucket_space_get_bucket_acl.rs](src/bin/bucket_space_get_bucket_acl.rs) | GetBucketAcl |
| [bucket_space_list_objects_v2.rs](src/bin/bucket_space_list_objects_v2.rs) | ListObjectsV2 (`--prefix`, `--max-keys`) |
| [bucket_space_put_object.rs](src/bin/bucket_space_put_object.rs) | PutObject |
| [bucket_space_get_object.rs](src/bin/bucket_space_get_object.rs) | GetObject |
| [bucket_space_delete_object.rs](src/bin/bucket_space_delete_object.rs) | DeleteObject |
| [bucket_space_delete_bucket.rs](src/bin/bucket_space_delete_bucket.rs) | DeleteBucket of a space, which has to be empty |
| [bucket_space_helper.rs](src/bin/bucket_space_helper.rs) | GetBucketInfo of a space through a plain client (`BucketSpaceHelper::to_bucket_name`) |

The parent a space is created under is named by its physical name in the
`x-oss-agentic-bucket` header instead of being addressed; the sample builds that name from the
same short name, account id and region the client expands with.

To reach a space from a client that knows nothing about agentic buckets, resolve the name with
`BucketSpaceHelper::to_bucket_name()` and pass the result to a plain client.
[bucket_space_helper.rs](src/bin/bucket_space_helper.rs) does that for one read, and the same
resolved name works as `--bucket` in the samples of [../api/INDEX.md](../api/INDEX.md).
