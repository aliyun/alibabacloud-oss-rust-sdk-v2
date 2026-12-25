# API Samples

One sample per implemented API, one binary each under `src/bin/`. All samples
use the async `Client`; see [../INDEX.md](../INDEX.md) for configuration and
credentials.

Run a sample from this directory with `cargo run --bin <sample> -- <arguments>`,
for example `cargo run --bin put_object -- --region cn-hangzhou --bucket
my-bucket --key my-object`.

## Service

| Sample | API |
|--------|-----|
| [list_buckets.rs](src/bin/list_buckets.rs) | ListBuckets |
| [list_buckets_paginator.rs](src/bin/list_buckets_paginator.rs) | ListBuckets through its paginator |
| [describe_regions.rs](src/bin/describe_regions.rs) | DescribeRegions |
| [put_public_access_block.rs](src/bin/put_public_access_block.rs) | PutPublicAccessBlock |
| [get_public_access_block.rs](src/bin/get_public_access_block.rs) | GetPublicAccessBlock |
| [delete_public_access_block.rs](src/bin/delete_public_access_block.rs) | DeletePublicAccessBlock |

## Bucket

| Sample | API |
|--------|-----|
| [put_bucket.rs](src/bin/put_bucket.rs) | PutBucket |
| [delete_bucket.rs](src/bin/delete_bucket.rs) | DeleteBucket |
| [get_bucket_acl.rs](src/bin/get_bucket_acl.rs) | GetBucketAcl |
| [put_bucket_acl.rs](src/bin/put_bucket_acl.rs) | PutBucketAcl |
| [get_bucket_info.rs](src/bin/get_bucket_info.rs) | GetBucketInfo |
| [get_bucket_location.rs](src/bin/get_bucket_location.rs) | GetBucketLocation |
| [get_bucket_stat.rs](src/bin/get_bucket_stat.rs) | GetBucketStat |
| [list_objects.rs](src/bin/list_objects.rs) | ListObjects |
| [list_objects_v2.rs](src/bin/list_objects_v2.rs) | ListObjectsV2 |
| [list_objects_v2_paginator.rs](src/bin/list_objects_v2_paginator.rs) | ListObjectsV2 through its paginator |
| [put_bucket_versioning.rs](src/bin/put_bucket_versioning.rs) | PutBucketVersioning |
| [get_bucket_versioning.rs](src/bin/get_bucket_versioning.rs) | GetBucketVersioning |
| [list_object_versions.rs](src/bin/list_object_versions.rs) | ListObjectVersions |
| [put_bucket_referer.rs](src/bin/put_bucket_referer.rs) | PutBucketReferer |
| [get_bucket_referer.rs](src/bin/get_bucket_referer.rs) | GetBucketReferer |
| [put_bucket_cors.rs](src/bin/put_bucket_cors.rs) | PutBucketCors |
| [get_bucket_cors.rs](src/bin/get_bucket_cors.rs) | GetBucketCors |
| [delete_bucket_cors.rs](src/bin/delete_bucket_cors.rs) | DeleteBucketCors |
| [option_object.rs](src/bin/option_object.rs) | OptionObject |
| [put_bucket_encryption.rs](src/bin/put_bucket_encryption.rs) | PutBucketEncryption |
| [get_bucket_encryption.rs](src/bin/get_bucket_encryption.rs) | GetBucketEncryption |
| [delete_bucket_encryption.rs](src/bin/delete_bucket_encryption.rs) | DeleteBucketEncryption |
| [put_bucket_logging.rs](src/bin/put_bucket_logging.rs) | PutBucketLogging |
| [get_bucket_logging.rs](src/bin/get_bucket_logging.rs) | GetBucketLogging |
| [delete_bucket_logging.rs](src/bin/delete_bucket_logging.rs) | DeleteBucketLogging |
| [put_user_defined_log_fields_config.rs](src/bin/put_user_defined_log_fields_config.rs) | PutUserDefinedLogFieldsConfig |
| [get_user_defined_log_fields_config.rs](src/bin/get_user_defined_log_fields_config.rs) | GetUserDefinedLogFieldsConfig |
| [delete_user_defined_log_fields_config.rs](src/bin/delete_user_defined_log_fields_config.rs) | DeleteUserDefinedLogFieldsConfig |
| [put_bucket_policy.rs](src/bin/put_bucket_policy.rs) | PutBucketPolicy |
| [get_bucket_policy.rs](src/bin/get_bucket_policy.rs) | GetBucketPolicy |
| [delete_bucket_policy.rs](src/bin/delete_bucket_policy.rs) | DeleteBucketPolicy |
| [get_bucket_policy_status.rs](src/bin/get_bucket_policy_status.rs) | GetBucketPolicyStatus |
| [put_bucket_request_payment.rs](src/bin/put_bucket_request_payment.rs) | PutBucketRequestPayment |
| [get_bucket_request_payment.rs](src/bin/get_bucket_request_payment.rs) | GetBucketRequestPayment |
| [put_bucket_resource_group.rs](src/bin/put_bucket_resource_group.rs) | PutBucketResourceGroup |
| [get_bucket_resource_group.rs](src/bin/get_bucket_resource_group.rs) | GetBucketResourceGroup |
| [put_bucket_tags.rs](src/bin/put_bucket_tags.rs) | PutBucketTags |
| [get_bucket_tags.rs](src/bin/get_bucket_tags.rs) | GetBucketTags |
| [delete_bucket_tags.rs](src/bin/delete_bucket_tags.rs) | DeleteBucketTags |
| [put_bucket_transfer_acceleration.rs](src/bin/put_bucket_transfer_acceleration.rs) | PutBucketTransferAcceleration |
| [get_bucket_transfer_acceleration.rs](src/bin/get_bucket_transfer_acceleration.rs) | GetBucketTransferAcceleration |
| [put_bucket_access_monitor.rs](src/bin/put_bucket_access_monitor.rs) | PutBucketAccessMonitor |
| [get_bucket_access_monitor.rs](src/bin/get_bucket_access_monitor.rs) | GetBucketAccessMonitor |
| [put_bucket_https_config.rs](src/bin/put_bucket_https_config.rs) | PutBucketHttpsConfig |
| [get_bucket_https_config.rs](src/bin/get_bucket_https_config.rs) | GetBucketHttpsConfig |
| [put_bucket_archive_direct_read.rs](src/bin/put_bucket_archive_direct_read.rs) | PutBucketArchiveDirectRead |
| [get_bucket_archive_direct_read.rs](src/bin/get_bucket_archive_direct_read.rs) | GetBucketArchiveDirectRead |
| [put_bucket_public_access_block.rs](src/bin/put_bucket_public_access_block.rs) | PutBucketPublicAccessBlock |
| [get_bucket_public_access_block.rs](src/bin/get_bucket_public_access_block.rs) | GetBucketPublicAccessBlock |
| [delete_bucket_public_access_block.rs](src/bin/delete_bucket_public_access_block.rs) | DeleteBucketPublicAccessBlock |

## Object

| Sample | API |
|--------|-----|
| [put_object.rs](src/bin/put_object.rs) | PutObject |
| [get_object.rs](src/bin/get_object.rs) | GetObject |
| [head_object.rs](src/bin/head_object.rs) | HeadObject |
| [delete_object.rs](src/bin/delete_object.rs) | DeleteObject |
| [copy_object.rs](src/bin/copy_object.rs) | CopyObject |
| [delete_multiple_objects.rs](src/bin/delete_multiple_objects.rs) | DeleteMultipleObjects |
| [get_object_meta.rs](src/bin/get_object_meta.rs) | GetObjectMeta |
| [append_object.rs](src/bin/append_object.rs) | AppendObject (chained CRC64 check) |
| [seal_append_object.rs](src/bin/seal_append_object.rs) | SealAppendObject |
| [restore_object.rs](src/bin/restore_object.rs) | RestoreObject |
| [clean_restored_object.rs](src/bin/clean_restored_object.rs) | CleanRestoredObject |
| [process_object.rs](src/bin/process_object.rs) | ProcessObject |
| [async_process_object.rs](src/bin/async_process_object.rs) | AsyncProcessObject |
| [put_symlink.rs](src/bin/put_symlink.rs) | PutSymlink |
| [get_symlink.rs](src/bin/get_symlink.rs) | GetSymlink |
| [put_object_tagging.rs](src/bin/put_object_tagging.rs) | PutObjectTagging |
| [get_object_tagging.rs](src/bin/get_object_tagging.rs) | GetObjectTagging |
| [delete_object_tagging.rs](src/bin/delete_object_tagging.rs) | DeleteObjectTagging |
| [get_object_acl.rs](src/bin/get_object_acl.rs) | GetObjectAcl |
| [put_object_acl.rs](src/bin/put_object_acl.rs) | PutObjectAcl |

## Multipart Upload

| Sample | API |
|--------|-----|
| [initiate_multipart_upload.rs](src/bin/initiate_multipart_upload.rs) | InitiateMultipartUpload |
| [upload_part.rs](src/bin/upload_part.rs) | UploadPart |
| [upload_part_copy.rs](src/bin/upload_part_copy.rs) | UploadPartCopy |
| [list_parts.rs](src/bin/list_parts.rs) | ListParts |
| [complete_multipart_upload.rs](src/bin/complete_multipart_upload.rs) | CompleteMultipartUpload (full flow) |
| [abort_multipart_upload.rs](src/bin/abort_multipart_upload.rs) | AbortMultipartUpload |
| [list_multipart_uploads.rs](src/bin/list_multipart_uploads.rs) | ListMultipartUploads |

## Extension

| Sample | API |
|--------|-----|
| [is_object_exist.rs](src/bin/is_object_exist.rs) | IsObjectExist (built on GetObjectMeta) |
| [is_bucket_exist.rs](src/bin/is_bucket_exist.rs) | IsBucketExist (built on GetBucketAcl) |
| [open_object.rs](src/bin/open_object.rs) | ReadOnlyFile through `open_object` (metadata, read, seek) |
| [open_object_with_options.rs](src/bin/open_object_with_options.rs) | ReadOnlyFile through `open_object_with_options` (prefetch window, version, request options) |
| [create_writable_object.rs](src/bin/create_writable_object.rs) | WriteOnlyFile through `create_writable_object` (sequential write, published on close) |
| [create_writable_object_with_options.rs](src/bin/create_writable_object_with_options.rs) | WriteOnlyFile through `create_writable_object_with_options` (part size, concurrency, object attributes, checkpoint) |
| [open_writable_object.rs](src/bin/open_writable_object.rs) | WriteOnlyFile through `open_writable_object_with_options` (resume from a WriteCheckpoint) |
| [open_appendable_object.rs](src/bin/open_appendable_object.rs) | AppendOnlyFile through `open_appendable_object` (append at the end, reopen, read back) |
| [open_appendable_object_with_options.rs](src/bin/open_appendable_object_with_options.rs) | AppendOnlyFile through `open_appendable_object_with_options` (creation attributes, confirmed writes, streamed body) |

## Generic

| Sample | API |
|--------|-----|
| [invoke_operation.rs](src/bin/invoke_operation.rs) | InvokeOperation (raw OperationInput) |
