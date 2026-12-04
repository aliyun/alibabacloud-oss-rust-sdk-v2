# Samples

Samples are organized as one sample per API under `api/`, feature-oriented
samples under `scenario/`, and shared helpers in `common/`.

## Directory Structure

| Directory | Description |
|-----------|-------------|
| [api/](api/INDEX.md) | One sample per implemented API (async client) |
| [scenario/](scenario/INDEX.md) | Scenario samples: quickstart, file upload, bucket management, error handling |
| common/ | Shared helpers (`common/mod.rs`): argument parsing, client creation, error printing |

The Rust SDK is async-only, so there is no sync/async split.

## Configuration

Samples take command-line arguments:

- `--region <region>` (required)
- `--bucket <bucket>` / `--key <key>` (required by most samples)
- `--endpoint <endpoint>` (optional)
- sample-specific flags such as `--upload-id`, `--part-number`, `--acl`, `--prefix`

Credentials are read from environment variables via
`EnvironmentVariableCredentialsProvider`:

```bash
export OSS_ACCESS_KEY_ID=<your-access-key-id>
export OSS_ACCESS_KEY_SECRET=<your-access-key-secret>
```

## Run

```bash
# Per-API samples
cargo run --example put_object -- --region cn-hangzhou --bucket my-bucket --key my-object
cargo run --example get_object -- --region cn-hangzhou --bucket my-bucket --key my-object
cargo run --example list_buckets -- --region cn-hangzhou

# Multipart upload flow
cargo run --example initiate_multipart_upload -- --region cn-hangzhou --bucket my-bucket --key my-object
cargo run --example upload_part -- --region cn-hangzhou --bucket my-bucket --key my-object --upload-id <id> --part-number 1
cargo run --example complete_multipart_upload -- --region cn-hangzhou --bucket my-bucket --key my-object

# Scenario samples
cargo run --example quickstart -- --region cn-hangzhou --bucket my-bucket
cargo run --example error_handling -- --region cn-hangzhou --bucket my-bucket
```

On failure every sample prints the OSS error code, message, EC and request id.