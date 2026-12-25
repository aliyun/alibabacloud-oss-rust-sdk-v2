//! Demonstrates: a closure hands the client its keys, and its own failure reaches the caller.
//!
//! Run: cargo run --bin function_provider -- --region <region> --bucket <bucket>

use std::sync::Arc;

use alibabacloud_oss_v2::ClientError;
use alibabacloud_oss_v2::RequestBody;
use alibabacloud_oss_v2::client::Client;
use alibabacloud_oss_v2::config::Config;
use alibabacloud_oss_v2::credential::{Credentials, CredentialsProvider, CredentialsProviderFunc};
use alibabacloud_oss_v2::models::{HeadObjectRequest, PutObjectRequest};

const KEY: &str = "samples/credentials/function.txt";
const BODY: &[u8] = b"Keys handed over by a closure.\n";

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

    // The application keeps the keys somewhere of its own: a config object, a
    // secrets manager handle, a file it parsed at startup. The closure is the seam.
    let id = std::env::var("OSS_ACCESS_KEY_ID").unwrap_or_default();
    let secret = std::env::var("OSS_ACCESS_KEY_SECRET").unwrap_or_default();
    let token = std::env::var("OSS_SESSION_TOKEN").unwrap_or_default();
    let provider = CredentialsProviderFunc {
        func: Arc::new(move || {
            Ok(Credentials {
                access_key_id: id.clone(),
                access_key_secret: secret.clone(),
                security_token: token.clone(),
                ..Default::default()
            })
        }),
    };
    let client = client_with(Arc::new(provider));
    client
        .put_object(
            &PutObjectRequest::default()
                .with_bucket(&bucket)
                .with_key(KEY)
                .with_body(RequestBody::from_bytes(BODY)),
        )
        .await?;
    let head = client
        .head_object(
            &HeadObjectRequest::default()
                .with_bucket(&bucket)
                .with_key(KEY),
        )
        .await?;
    if head.content_length() != BODY.len() as i64 {
        return Err(format!(
            "the closure's keys left {} bytes at {}",
            head.content_length(),
            KEY
        )
        .into());
    }
    println!(
        "function provider stored and read back {} bytes",
        head.content_length()
    );

    // A closure that cannot answer stops the call before it is signed.
    let sealed = CredentialsProviderFunc {
        func: Arc::new(|| -> Result<Credentials, SampleError> {
            Err("the vault is sealed".into())
        }),
    };
    let client = client_with(Arc::new(sealed));
    match client
        .head_object(
            &HeadObjectRequest::default()
                .with_bucket(&bucket)
                .with_key(KEY),
        )
        .await
    {
        Ok(_) => return Err("a call with a sealed vault went out".into()),
        Err(err) => {
            let Some(client_err) = err.downcast_ref::<ClientError>() else {
                return Err(format!("a sealed vault was reported by the service: {err}").into());
            };
            if client_err.code() != "CredentialsFetchException" {
                return Err(format!(
                    "a sealed vault was reported as {}: {err}",
                    client_err.code()
                )
                .into());
            }
            let cause = std::error::Error::source(client_err)
                .map(|e| e.to_string())
                .unwrap_or_default();
            if !cause.contains("vault is sealed") {
                return Err(format!("the cause did not reach the caller: {cause}").into());
            }
            println!("function provider failed before signing: {err}");
        }
    }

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
