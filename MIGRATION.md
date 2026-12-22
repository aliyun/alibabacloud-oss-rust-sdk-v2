# Migration Guide

[Chinese](MIGRATION_CN.md)

This guide covers the move from the preview crate `alibabacloud-oss-sdk-rust-v2` 0.1.x to `alibabacloud-oss-v2`. The library was renamed and the model types were merged into it: an upgrade is a replacement of the crate name and of a few module paths, and the operations and the client methods keep their shape.

## Major breaking changes

- The package is renamed from `alibabacloud-oss-sdk-rust-v2` to `alibabacloud-oss-v2`, and the crate identifier from `alibabacloud_oss_sdk_rust_v2` to `alibabacloud_oss_v2`.
- `alibabacloud-oss-sdk-rust-v2-api-model` is no longer a separate crate; its types are served from `alibabacloud_oss_v2::models`.
- Request and result types move out of `api::bucket` and `api::object` into a single `models` module.
- Credential providers move from `credential::providers::` to `credential::`.
- The `BodyContent` enum is replaced by `RequestBody`, whose factory functions return `Arc<dyn ByteContent>`.
- The minimum supported Rust version rises from 1.69 to 1.87, and the crate is built with edition 2024.
- The default `User-Agent` product token changes from `alibabacloud-oss-sdk-rust-v2` to `alibabacloud-rust-sdk-v2`.

## Minimum Rust version

The 1.x line requires Rust 1.87 or later. 0.1.x supported Rust 1.69.

## Installing the crate

The crate is installed from crates.io:

```toml
[dependencies]
alibabacloud-oss-v2 = "1.0.0"
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
```

0.1.x was installed from crates.io under the old name:

```toml
[dependencies]
alibabacloud-oss-sdk-rust-v2 = "0.1.0-delta.1"
```

## Renaming the crate

| 0.1.x | 1.x | Notes |
|:------|:----|:------|
| `alibabacloud_oss_sdk_rust_v2` | `alibabacloud_oss_v2` | Renamed |
| `alibabacloud_oss_sdk_rust_v2_api_model` | `alibabacloud_oss_v2::models` | Merged into the crate |

The identifier appears in every `use` statement, in path-qualified types, and in generated documentation links.

```rust
// 0.1.x
use alibabacloud_oss_sdk_rust_v2::{
    api::bucket::GetBucketInfoRequest,
    api::object::{GetObjectRequest, PutObjectRequest},
    client::Client,
    config::Config,
    credential::providers::StaticCredentialsProvider,
    BodyContent,
};

// 1.x
use alibabacloud_oss_v2::{
    client::Client,
    config::Config,
    credential::StaticCredentialsProvider,
    models::{GetBucketInfoRequest, GetObjectRequest, PutObjectRequest},
    RequestBody,
};
```

## Module paths

| 0.1.x | 1.x | Notes |
|:------|:----|:------|
| `api::bucket` | `models` | Merged |
| `api::object` | `models` | Merged |
| `api::service` | `models` | Merged |
| `credential::providers::AnonymousCredentialsProvider` | `credential::AnonymousCredentialsProvider` | Flattened |
| `credential::providers::StaticCredentialsProvider` | `credential::StaticCredentialsProvider` | Flattened |
| `client`, `config`, `credential`, `log`, `retry`, `signer`, `transport`, `utils` | same | Unchanged |
| -- | `agentic`, `paginator` | New in 1.x |

## Request bodies

`BodyContent` was an enum whose variants carried a payload, a length, and an optional MD5 digest. `RequestBody` is a factory whose functions return `Arc<dyn ByteContent>`, which is the type the request `body` fields now carry.

```rust
// 0.1.x
body: Some(BodyContent::from_text("Hello OSS!".to_string(), None)),

// 1.x
body: Some(RequestBody::from_string("Hello OSS!")),
```

## User-Agent

Requests are sent with the product token `alibabacloud-rust-sdk-v2`, followed by the crate version. If a server-side access log filter or a bucket policy matched the older token, update the value. The token is not derived from the crate name and is unaffected by the rename.

## More to read

The [README](README.md) holds the quick start, and [`samples`](samples/INDEX.md) holds one runnable example per API.
