# Samples

Samples are standalone crates under a `samples/` workspace, separate from the
SDK package, so a sample may depend on other repositories without affecting how
the SDK itself builds.

## Directory Structure

| Directory | Crate | Description |
|-----------|-------|-------------|
| [api/](api/INDEX.md) | `oss-samples-api` | One sample per implemented API, each under `src/bin/`; the library part exposes the shared helpers in `src/common/` |
| [agentic-api/](agentic-api/INDEX.md) | `oss-samples-agentic-api` | One sample per agentic API, plus the bucket space samples that drive a space through its own client and through a plain client |
| [scenario/](scenario/INDEX.md) | `oss-sample-<name>` | Scenario samples: one crate per topic, one standalone Rust source file per case |

The Rust SDK is async-only, so there is no sync/async split.

## Configuration

Per-API and scenario samples send requests to OSS. They use the following command-line
arguments; see the [scenario index](scenario/INDEX.md) for each case's prerequisites.

- `--region <region>` (required)
- `--bucket <bucket>` / `--key <key>` (required by most samples)
- `--endpoint <endpoint>` (optional)
- `--account-id <id>` (required by the
  [agentic samples](agentic-api/INDEX.md#naming), whose bucket names the client expands)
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

The agentic samples run from their own crate and take `--account-id`, the id the client
expands into the bucket name. `--bucket` is the short name:

```bash
cd samples/agentic-api
cargo run --bin create_agentic_bucket -- --region cn-hangzhou --account-id <id> --bucket my-ab
cargo run --bin list_bucket_spaces -- --region cn-hangzhou --account-id <id> --bucket my-ab
cargo run --bin bucket_space_put_object -- --region cn-hangzhou --account-id <id> --bucket my-ab --key my-object
```

Run a scenario sample from its own crate directory:
```bash
cd samples/scenario/quickstart
cargo run -- --region cn-hangzhou --bucket my-bucket
```

A topic crate that carries several cases names the case with `--bin`, from its
own directory: `cargo run --bin <case>`. The [scenario index](scenario/INDEX.md)
lists the arguments for each case.

Every command can also be issued from `samples/` with `-p <crate>`, for example
`cargo run -p oss-samples-api --bin put_object -- --region cn-hangzhou --bucket my-bucket --key my-object`,
or `cargo run -p oss-samples-agentic-api --bin get_agentic_bucket -- --region cn-hangzhou --account-id <id> --bucket my-ab`.

To compile every sample without running one:

```bash
cd samples
cargo check --workspace --all-targets
```

The shared sample error helper prints the OSS error code, message, EC, and request ID for service errors.
