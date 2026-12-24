# Alibaba Cloud OSS SDK for Rust V2

[![GitHub version](https://badge.fury.io/gh/aliyun%2Falibabacloud-oss-rust-sdk-v2.svg)](https://badge.fury.io/gh/aliyun%2Falibabacloud-oss-rust-sdk-v2)

alibabacloud-oss-rust-sdk-v2 is the developer preview for the v2 of the OSS SDK for the Rust programming language

## [中文文档](README_CN.md)

## About

> - This Rust SDK is based on the official APIs of [Alibaba Cloud OSS](http://www.aliyun.com/product/oss/).
> - Alibaba Cloud Object Storage Service (OSS) is a cloud storage service provided by Alibaba Cloud, featuring massive capacity, security, a low cost, and high reliability.
> - The OSS can store any type of files and therefore applies to various websites, development enterprises and developers.
> - With this SDK, you can upload, download and manage data on any app anytime and anywhere conveniently.

## Requirements

> - Rust 1.87 or later (edition 2024)
> - [tokio](https://tokio.rs) 1.x async runtime
> - Supported platforms: Linux, macOS, Windows

## Features

- **Typed API Coverage** -- object, multipart upload, bucket management, service-level APIs, etc.; one typed request/result pair per operation
- **Generic API** -- `invoke_operation()` for calling any OSS API without typed request/response models
- **Async** -- fully asynchronous, tokio-based client
- **Executor Stack** -- middleware pipeline (Retryer -> Signer -> ResponseChecker -> Transport), following the OSS V2 architecture
- **Automatic Retry** -- configurable retry with exponential backoff for transient failures
- **V4 & V1 Signatures** -- OSS4-HMAC-SHA256 (V4) and legacy V1 request signing
- **Multiple Credential Providers** -- environment variables, static credentials (incl. STS token), ECS RAM role, external process, anonymous, custom providers
- **Flexible Request Body** -- construct from text, bytes, or an async stream
- **Paginators** -- `paginator()` walks every page of a listing, through `has_next()`/`next_page()` or a `Stream`
- **Existence Checks** -- `is_object_exist()` and `is_bucket_exist()` turn one metadata request into a `bool`
- **File-Like API** -- read and seek OSS objects asynchronously, with optional concurrent prefetch
- **Agentic Bucket APIs** -- `AgenticBucketClient` and `new_bucket_space_client()` for the agentic bucket and its bucket spaces, expanding a short name into the `{bucket}-{account-id}-{region}-ab-apsr` / `-bs-apsr` name the request is signed with
- **Configurable Transport & Endpoints** -- timeouts, proxy, path-style/CNAME, internal/dual-stack/accelerate endpoints
- **Logging** -- configurable log level and custom log printer

## Installing

### Use in your project

Add the crate as a git dependency:

```toml
[dependencies]
alibabacloud-oss-v2 = { git = "https://github.com/aliyun/alibabacloud-oss-rust-sdk-v2.git" }
futures-util = "0.3"      # reading a streamed response body
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
```

Cargo reads the crate from the default branch of the repository. A `rev` or a
`tag` pins one of its states in place of a branch that moves:

```toml
alibabacloud-oss-v2 = { git = "https://github.com/aliyun/alibabacloud-oss-rust-sdk-v2.git", rev = "<commit>" }
alibabacloud-oss-v2 = { git = "https://github.com/aliyun/alibabacloud-oss-rust-sdk-v2.git", tag = "<tag>" }
```

### Build from source

```bash
git clone https://github.com/aliyun/alibabacloud-oss-rust-sdk-v2.git
cd alibabacloud-oss-rust-sdk-v2
cargo build --workspace
cargo test --workspace    # integration tests skip without OSS_TEST_* env vars
```

## Quick Start

Set your credentials via environment variables before running:

```bash
export OSS_ACCESS_KEY_ID="your_access_key_id"
export OSS_ACCESS_KEY_SECRET="your_access_key_secret"
```

```rust
use alibabacloud_oss_v2::{
    RequestBody, SignatureVersion,
    client::Client,
    config::Config,
    credential::EnvironmentVariableCredentialsProvider,
    models::{GetObjectRequest, PutObjectRequest},
};
use futures_util::TryStreamExt;
use std::sync::Arc;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let config = Config::default()
        .with_region("cn-hangzhou")
        .with_credentials_provider(Arc::new(EnvironmentVariableCredentialsProvider::new()))
        .with_signature_version(SignatureVersion::V4);
    let client = Client::new(&config)?;
    let bucket = "your-bucket-name";

    // Upload an object, as a struct literal; the chained setters build the same request
    let request = PutObjectRequest {
        bucket: Some(bucket.to_string()),
        key: Some("hello.txt".to_string()),
        body: Some(RequestBody::from_string("Hello OSS!")),
        ..Default::default()
    };
    let result = client.put_object(&request).await?;
    println!("ETag: {}", result.etag());

    // Download the object, with the chained setters
    let request = GetObjectRequest::default()
        .with_bucket(bucket)
        .with_key("hello.txt");
    let mut result = client.get_object(&request).await?;
    // The body is a stream; every chunk is taken from the stream the result keeps.
    let mut data: Vec<u8> = Vec::new();
    while let Some(chunk) = result.body_mut().try_next().await? {
        data.extend_from_slice(&chunk);
    }
    println!("Content: {}", String::from_utf8_lossy(&data));

    Ok(())
}
```

## Error Handling

Operations return `Result<T, Box<dyn std::error::Error + Send + Sync>>`.
Service-side failures carry a `ServiceError` with the parsed OSS error details:

```rust
match client.get_object(&request).await {
    Ok(_) => { /* use the result */ }
    Err(e) => {
        if let Some(se) = e.downcast_ref::<alibabacloud_oss_v2::ServiceError>() {
            eprintln!("Status: {}", se.status_code());
            eprintln!("Code: {}", se.error_code());
            eprintln!("Message: {}", se.error_message());
            eprintln!("EC: {}", se.ec());
            eprintln!("Request ID: {}", se.request_id());
            eprintln!("Request Target: {}", se.request_target());
            // The first-level elements of the XML body are collected by name.
            eprintln!("HostId: {:?}", se.field("HostId"));
        } else {
            eprintln!("Client-side error: {}", e);
        }
    }
}
```

See the [error_handling](samples/scenario/error_handling/src/main.rs) sample for
classification and handling of common errors (404, access denied, invalid input).

## Thread Safety

The client is `Send + Sync`: a single `Client` can be shared across threads
(e.g. via `Arc<Client>`) and used concurrently from multiple tasks. Request and
result types are `Send` and can be moved between threads; streaming bodies are
owned by a single consumer and are therefore not `Sync`.

## Complete Samples

More samples can be found in the [`samples`](samples/INDEX.md) directory:
one sample per implemented API under `api/`, one per agentic API and bucket space
under `agentic-api/`, and scenario samples (quickstart,
file upload, bucket management, error handling) under `scenario/`.

Samples are standalone crates, so run them from their own directory:

```bash
cd samples/api
cargo run --bin put_object -- --region cn-hangzhou --bucket my-bucket --key my-object
```

## Migration Guide

If you are upgrading from the preview crate `alibabacloud-oss-sdk-rust-v2` 0.1.x,
see the [Migration Guide](MIGRATION.md) for the package rename, the install
line, and the moved module paths.

## Testing

```bash
cargo test --workspace    # unit tests run offline; integration tests need OSS_TEST_* env vars
```

See [tests/INDEX.md](tests/INDEX.md) for the test layout, integration-test
configuration, and conventions.

## License

> - Apache-2.0, see [license file](LICENSE)
