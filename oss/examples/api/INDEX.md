# API Samples

One sample per implemented API. All samples use the async `Client` with V4
signing; see [../INDEX.md](../INDEX.md) for configuration and credentials.

## Service

| Sample | API |
|--------|-----|
| [list_buckets.rs](list_buckets.rs) | ListBuckets |

## Bucket

| Sample | API |
|--------|-----|
| [create_bucket.rs](create_bucket.rs) | CreateBucket |
| [delete_bucket.rs](delete_bucket.rs) | DeleteBucket |
| [get_bucket_acl.rs](get_bucket_acl.rs) | GetBucketAcl |
| [put_bucket_acl.rs](put_bucket_acl.rs) | PutBucketAcl |
| [get_bucket_info.rs](get_bucket_info.rs) | GetBucketInfo |
| [list_objects_v2.rs](list_objects_v2.rs) | ListObjectsV2 |

## Object

| Sample | API |
|--------|-----|
| [put_object.rs](put_object.rs) | PutObject |
| [get_object.rs](get_object.rs) | GetObject |
| [head_object.rs](head_object.rs) | HeadObject |
| [delete_object.rs](delete_object.rs) | DeleteObject |
| [copy_object.rs](copy_object.rs) | CopyObject |
| [delete_multiple_objects.rs](delete_multiple_objects.rs) | DeleteMultipleObjects |
| [get_object_meta.rs](get_object_meta.rs) | GetObjectMeta |
| [get_object_acl.rs](get_object_acl.rs) | GetObjectAcl |
| [put_object_acl.rs](put_object_acl.rs) | PutObjectAcl |

## Multipart Upload

| Sample | API |
|--------|-----|
| [initiate_multipart_upload.rs](initiate_multipart_upload.rs) | InitiateMultipartUpload |
| [upload_part.rs](upload_part.rs) | UploadPart |
| [upload_part_copy.rs](upload_part_copy.rs) | UploadPartCopy |
| [list_parts.rs](list_parts.rs) | ListParts |
| [complete_multipart_upload.rs](complete_multipart_upload.rs) | CompleteMultipartUpload (full flow) |
| [abort_multipart_upload.rs](abort_multipart_upload.rs) | AbortMultipartUpload |
| [list_multipart_uploads.rs](list_multipart_uploads.rs) | ListMultipartUploads |

## Generic

| Sample | API |
|--------|-----|
| [invoke_operation.rs](invoke_operation.rs) | InvokeOperation (raw OperationInput) |