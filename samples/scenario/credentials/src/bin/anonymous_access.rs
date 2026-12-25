//! Demonstrates: the anonymous provider sends requests unsigned, on the wire and in a presigned URL.
//!
//! Run: cargo run --bin anonymous_access -- --region <region> --bucket <bucket>

use std::sync::Arc;

use alibabacloud_oss_v2::RequestBody;
use alibabacloud_oss_v2::ServiceError;
use alibabacloud_oss_v2::client::{Client, PresignOptions};
use alibabacloud_oss_v2::config::Config;
use alibabacloud_oss_v2::credential::{
    AnonymousCredentialsProvider, CredentialsProvider, EnvironmentVariableCredentialsProvider,
};
use alibabacloud_oss_v2::models::{GetObjectRequest, HeadObjectRequest, PutObjectRequest};

const KEY: &str = "samples/credentials/anonymous.txt";
const BODY: &[u8] = b"An object that a signed client can read and an anonymous one cannot.\n";

type SampleError = Box<dyn std::error::Error + Send + Sync>;

#[tokio::main]
async fn main() -> Result<(), SampleError> {
    let (region, bucket, endpoint) = parse_args();
    let mut config = Config::default().with_region(&region);
    if !endpoint.is_empty() {
        config = config.with_endpoint(&endpoint);
    }
    let client_with = |provider: Arc<dyn CredentialsProvider>| {
        Client::from_config(&config.clone().with_credentials_provider(provider))
    };
    let signed = client_with(Arc::new(EnvironmentVariableCredentialsProvider::new()));
    let anonymous = client_with(Arc::new(AnonymousCredentialsProvider::new()));

    signed
        .put_object(
            &PutObjectRequest::default()
                .with_bucket(&bucket)
                .with_key(KEY)
                .with_body(RequestBody::from_bytes(BODY)),
        )
        .await?;
    let head = signed
        .head_object(
            &HeadObjectRequest::default()
                .with_bucket(&bucket)
                .with_key(KEY),
        )
        .await?;
    if head.content_length() != BODY.len() as i64 {
        return Err(format!(
            "the signed client reads {} bytes, expected {}",
            head.content_length(),
            BODY.len()
        )
        .into());
    }
    println!(
        "the signed client reads {} bytes from {}",
        head.content_length(),
        KEY
    );

    // The anonymous provider leaves the request alone: nothing is signed, and the
    // service answers it the way it answers any unauthenticated caller.
    match anonymous
        .head_object(
            &HeadObjectRequest::default()
                .with_bucket(&bucket)
                .with_key(KEY),
        )
        .await
    {
        Ok(_) => return Err("an anonymous read of a private object passed".into()),
        Err(err) => {
            let Some(service) = err.downcast_ref::<ServiceError>() else {
                return Err(format!("the anonymous read failed outside the service: {err}").into());
            };
            if service.status_code() != 403 {
                return Err(format!(
                    "the anonymous read was answered with {}: {}",
                    service.status_code(),
                    service.error_code()
                )
                .into());
            }
            println!(
                "the anonymous client was refused: {} ({})",
                service.error_code(),
                service.headers().get("x-oss-request-id").unwrap_or("")
            );
        }
    }

    // A URL signed by an anonymous client carries no signature.
    let unsigned = anonymous
        .presign(
            &GetObjectRequest::default()
                .with_bucket(&bucket)
                .with_key(KEY),
            PresignOptions::default(),
        )
        .await?;
    if unsigned.expiration.is_some()
        || !unsigned.signed_headers.is_empty()
        || unsigned.url.contains("x-oss-signature")
    {
        return Err(format!(
            "the anonymous url looks signed: expiration {:?}, {} signed headers",
            unsigned.expiration,
            unsigned.signed_headers.len()
        )
        .into());
    }
    let status = reqwest::Client::new()
        .get(&unsigned.url)
        .send()
        .await?
        .status();
    if status.is_success() {
        return Err(format!("an unsigned url read a private object: {status}").into());
    }
    println!("the anonymous url holds no signature, and gets {status}");

    Ok(())
}

fn parse_args() -> (String, String, String) {
    let mut region = String::new();
    let mut bucket = String::new();
    let mut endpoint = String::new();
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--region" => region = args.next().unwrap_or_default(),
            "--bucket" => bucket = args.next().unwrap_or_default(),
            "--endpoint" => endpoint = args.next().unwrap_or_default(),
            "--key" => {
                // This example uses a fixed key; consume the legacy option's value.
                args.next();
            }
            _ => {}
        }
    }
    if region.is_empty() || bucket.is_empty() {
        eprintln!("Usage: <sample> --region <region> --bucket <bucket> [--endpoint <endpoint>]");
        std::process::exit(1);
    }
    (region, bucket, endpoint)
}
