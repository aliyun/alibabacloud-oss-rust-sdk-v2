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

## Reading a streamed body

0.1.x published a `BodyDataReader` trait for reaching the response body of a result: `get_all_data()`, `take_body()`, `set_body()` and `try_next()` under `client`, and `get_all_data()`, `get_all_data_as_string()`, `take_body()`, `set_body_data()`, `get_cached_body_data()` under `types::operation`. 1.x has no such trait. A streamed body is read through the result model itself: `GetObjectResult` carries the inherent `body_mut()` and `take_body()`, and `OperationOutput` keeps its public `body` field. The body in 1.x is a plain `BodyStream`, not an `Option`, so a result always holds a readable stream and an empty one ends at once.

| 0.1.x | 1.x |
|:------|:----|
| `result.get_all_data().await` | a chunk loop over `result.body_mut()`, or `ResponseBody::Stream(result.take_body()).into_bytes().await` |
| `result.get_all_data_as_string().await` | the same bytes read to the end, then `String::from_utf8_lossy` |
| `result.try_next().await` | `result.body_mut().try_next().await`, from `futures_util::TryStreamExt` |
| `result.body`, a public `Option<BodyStream>` | none: the field stays crate-private, and `body_mut()` or `take_body()` reach the stream |
| `result.set_body(body)` | none: `take_body()` moves the stream out and leaves an empty one in its place |
| `result.set_body_data(data)`, `result.get_cached_body_data()` | none: a body is not cached by the result |
| `output.get_all_data().await` | `output.body.into_bytes().await` |

The stream type changed with the trait. 0.1.x handed out `Pin<Box<dyn Stream<Item = Result<Bytes, reqwest::Error>> + Send>>`; 1.x hands out the `BodyStream` struct, whose chunk error is `Box<dyn std::error::Error + Send + Sync>`. Leaving a read loop early is done with `result.body_mut().close()`, or by dropping the stream from `take_body()`.

```rust
use futures_util::TryStreamExt;

let mut data: Vec<u8> = Vec::new();
while let Some(chunk) = result.body_mut().try_next().await? {
    data.extend_from_slice(&chunk);
}
```

`body_mut()` hands the stream out by reference: a read cancelled while it waits on the body leaves the stream with the result, and the unread part stays reachable. `None` from a read means the body has ended, including after `take_body()`. Reading chunk by chunk needs `futures-util`, the crate whose `Stream` trait `BodyStream` implements.

## User-Agent

Requests are sent with the product token `alibabacloud-rust-sdk-v2`, followed by the crate version. If a server-side access log filter or a bucket policy matched the older token, update the value. The token is not derived from the crate name and is unaffected by the rename.

## More to read

The [README](README.md) holds the quick start, and [`samples`](samples/INDEX.md) holds one runnable example per API.
