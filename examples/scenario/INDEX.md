# Scenario Samples

Feature-oriented samples, grouped by scenario.

| Sample | Description | Run |
|--------|-------------|-----|
| [quickstart.rs](quickstart.rs) | Getting started: client setup and basic operations | `cargo run --example quickstart -- --region <region> --bucket <bucket>` |
| [file_upload.rs](file_upload.rs) | Upload text/binary content, metadata, multipart upload | `cargo run --example file_upload -- --region <region> --bucket <bucket>` |
| [bucket_management.rs](bucket_management.rs) | Bucket info, ACL, object listing | `cargo run --example bucket_management -- --region <region> --bucket <bucket>` |
| [error_handling.rs](error_handling.rs) | Error classification, ServiceError code/message output, retry configuration | `cargo run --example error_handling -- --region <region> --bucket <bucket>` |

Like the per-API samples, scenario samples take `--region --bucket [--endpoint]`
arguments and read credentials from `OSS_ACCESS_KEY_ID` / `OSS_ACCESS_KEY_SECRET`
environment variables via `EnvironmentVariableCredentialsProvider`.