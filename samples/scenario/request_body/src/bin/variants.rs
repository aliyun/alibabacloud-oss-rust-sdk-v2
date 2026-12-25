//! Upload text, a file, a one-shot stream, and shared bytes; verify each by reading it back.
//!
//! Run: cargo run --bin variants -- --region <region> --bucket <bucket>

use std::error::Error;
use std::io::Write;
use std::sync::Arc;

use alibabacloud_oss_v2::client::Client;
use alibabacloud_oss_v2::config::Config;
use alibabacloud_oss_v2::credential::EnvironmentVariableCredentialsProvider;
use alibabacloud_oss_v2::models::{DeleteObjectRequest, GetObjectRequest, PutObjectRequest};
use alibabacloud_oss_v2::{ByteStream, RequestBody, ServiceError};
use bytes::Bytes;
use futures_util::io::AsyncReadExt;

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error + Send + Sync>> {
    let mut region = String::new();
    let mut bucket = String::new();
    let mut endpoint = String::new();
    let mut args = std::env::args().skip(1);
    while let Some(flag) = args.next() {
        match flag.as_str() {
            "--region" => region = args.next().unwrap_or_default(),
            "--bucket" => bucket = args.next().unwrap_or_default(),
            "--endpoint" => endpoint = args.next().unwrap_or_default(),
            "--key" => {
                args.next(); // Accept but ignore the key, as this example generates its own.
            }
            _ => {}
        }
    }
    if region.is_empty() || bucket.is_empty() {
        eprintln!("Usage: <sample> --region <region> --bucket <bucket> [--endpoint <endpoint>]");
        std::process::exit(1);
    }
    let mut config = Config::default()
        .with_region(&region)
        .with_credentials_provider(Arc::new(EnvironmentVariableCredentialsProvider::new()));
    if !endpoint.is_empty() {
        config = config.with_endpoint(&endpoint);
    }
    let client = Client::from_config(&config);
    let prefix = format!("samples/request-body/{:032x}", rand::random::<u128>());

    const TEXT: &str = "Hello from a string!\n";
    const FILE: &[u8] = b"Hello from a file!\n";
    const STREAM: &[u8] = b"Hello from a stream!\n";
    const MEMORY: &[u8] = b"Hello from shared memory!\0";

    // Keep the file alive until uploading finishes. This body can reopen it for a retry.
    let mut file = tempfile::NamedTempFile::new()?;
    file.write_all(FILE)?;

    // The SDK takes ownership of the chunk stream; even with a known length it is one-shot.
    let (first, second) = STREAM.split_at(STREAM.len() / 2);
    let chunks =
        futures_util::stream::iter([first, second].map(|chunk| Ok(Bytes::from_static(chunk))));
    let cases = [
        (
            "from_string",
            RequestBody::from_string(TEXT.to_owned()),
            TEXT.as_bytes(),
        ),
        ("from_file", RequestBody::from_file(file.path()), FILE),
        (
            "from_stream",
            RequestBody::from_stream(ByteStream::new(chunks), Some(STREAM.len() as u64)),
            STREAM,
        ),
        // Bytes::from_static does not copy the buffer or require a caller-managed pointer.
        (
            "from_bytes",
            RequestBody::from_bytes(Bytes::from_static(MEMORY)),
            MEMORY,
        ),
    ];

    for (case, body, expected) in cases {
        let key = format!("{prefix}/{case}");
        let request = PutObjectRequest::default()
            .with_bucket(&bucket)
            .with_key(&key)
            .with_forbid_overwrite("true")
            .with_body(body);
        println!("{case}: uploading to {key}");
        let uploaded = client.put_object(&request).await?;

        let mut get = GetObjectRequest::default()
            .with_bucket(&bucket)
            .with_key(&key);
        let mut delete = DeleteObjectRequest::default()
            .with_bucket(&bucket)
            .with_key(&key);
        if !uploaded.version_id().is_empty() {
            get = get.with_version_id(uploaded.version_id());
            delete = delete.with_version_id(uploaded.version_id());
        }

        let verified = verify_upload(&client, &get, expected).await;
        // Only clean up confirmed uploads, even when verification failed.
        let deleted = client.delete_object(&delete).await;
        if let (Err(_), Err(err)) = (&verified, &deleted) {
            if let Some(e) = err.downcast_ref::<ServiceError>() {
                eprintln!(
                    "DeleteObject fail, status: {}, code: {}, message: {}, ec: {}, requestId: {}",
                    e.status_code(),
                    e.error_code(),
                    e.error_message(),
                    e.ec(),
                    e.request_id(),
                );
            } else {
                eprintln!("DeleteObject fail, error: {err}");
            }
        }
        verified?;
        deleted?;
        println!(
            "{case}: verified {} bytes and removed {key}",
            expected.len()
        );
    }
    Ok(())
}

async fn verify_upload(
    client: &Client,
    request: &GetObjectRequest,
    expected: &[u8],
) -> Result<(), Box<dyn Error + Send + Sync>> {
    let mut result = client.get_object(request).await?;
    let mut actual = Vec::new();
    result
        .take_body()
        .into_async_read()
        .read_to_end(&mut actual)
        .await?;
    if actual != expected {
        return Err(format!(
            "downloaded data differs from the {} uploaded bytes",
            expected.len()
        )
        .into());
    }
    Ok(())
}
