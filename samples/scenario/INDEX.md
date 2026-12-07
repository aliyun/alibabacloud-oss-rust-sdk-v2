# Scenario Samples

Feature-oriented samples, one crate per scenario. Each crate is independent, so
it can pull in other repositories alongside the SDK.

| Sample | Description | Run |
|--------|-------------|-----|
| [quickstart](quickstart/src/main.rs) | Getting started: client setup and basic operations | `cd quickstart && cargo run -- --region <region> --bucket <bucket>` |
| [file_upload](file_upload/src/main.rs) | Upload text/binary content, metadata, multipart upload | `cd file_upload && cargo run -- --region <region> --bucket <bucket>` |
| [bucket_management](bucket_management/src/main.rs) | Bucket info, ACL, object listing | `cd bucket_management && cargo run -- --region <region> --bucket <bucket>` |
| [error_handling](error_handling/src/main.rs) | Error classification, ServiceError code/message output, retry configuration | `cd error_handling && cargo run -- --region <region> --bucket <bucket>` |

Like the per-API samples, scenario samples take `--region --bucket [--endpoint]`
arguments and read credentials from `OSS_ACCESS_KEY_ID` / `OSS_ACCESS_KEY_SECRET`
environment variables via `EnvironmentVariableCredentialsProvider`. They reuse
the shared helpers exported by the `oss-samples-api` crate.
