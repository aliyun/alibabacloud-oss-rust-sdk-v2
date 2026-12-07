# Samples

Samples are standalone crates under a `samples/` workspace, separate from the
SDK package, so a sample may depend on other repositories without affecting how
the SDK itself builds.

## Directory Structure

| Directory | Crate | Description |
|-----------|-------|-------------|
| [api/](api/INDEX.md) | `oss-samples-api` | One sample per implemented API, each under `src/bin/`; the library part exposes the shared helpers in `src/common/` |
| [scenario/](scenario/INDEX.md) | `oss-sample-<name>` | Scenario samples: quickstart, file upload, bucket management, error handling, one crate each |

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

Run a per-API sample from `samples/api`, naming the sample with `--bin`:

```bash
cd samples/api
cargo run --bin put_object -- --region cn-hangzhou --bucket my-bucket --key my-object
cargo run --bin get_object -- --region cn-hangzhou --bucket my-bucket --key my-object
cargo run --bin list_buckets -- --region cn-hangzhou
```

Multipart upload is a sequence of samples that pass an upload id along:

```bash
cd samples/api
cargo run --bin initiate_multipart_upload -- --region cn-hangzhou --bucket my-bucket --key my-object
cargo run --bin upload_part -- --region cn-hangzhou --bucket my-bucket --key my-object --upload-id <id> --part-number 1
cargo run --bin complete_multipart_upload -- --region cn-hangzhou --bucket my-bucket --key my-object
```

Run a scenario sample from its own crate directory:

```bash
cd samples/scenario/quickstart
cargo run -- --region cn-hangzhou --bucket my-bucket

cd ../error_handling
cargo run -- --region cn-hangzhou --bucket my-bucket
```

Every command can also be issued from `samples/` with `-p <crate>`, for example
`cargo run -p oss-samples-api --bin put_object -- --region cn-hangzhou --bucket my-bucket --key my-object`.

To compile every sample without running one:

```bash
cd samples
cargo check --workspace --all-targets
```

On failure every sample prints the OSS error code, message, EC and request id.
