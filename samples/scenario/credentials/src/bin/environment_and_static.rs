//! Demonstrates: where a client gets its keys from, and how a bad source reports itself.
//!
//! Run: cargo run --bin environment_and_static -- --region <region> --bucket <bucket>

use std::sync::Arc;

use alibabacloud_oss_v2::ClientError;
use alibabacloud_oss_v2::RequestBody;
use alibabacloud_oss_v2::ServiceError;
use alibabacloud_oss_v2::client::Client;
use alibabacloud_oss_v2::config::Config;
use alibabacloud_oss_v2::credential::{
    CredentialsProvider, EnvironmentVariableCredentialsProvider, StaticCredentialsProvider,
};
use alibabacloud_oss_v2::models::{GetBucketInfoRequest, GetObjectRequest, PutObjectRequest};
use futures_util::TryStreamExt;

const KEY: &str = "samples/credentials/environment.txt";
const BODY: &str = "Keys read from the environment, then handed over by hand.\n";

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

    // The provider every other sample uses: it reads OSS_ACCESS_KEY_ID and
    // OSS_ACCESS_KEY_SECRET when a request is signed.
    let from_env = client_with(Arc::new(EnvironmentVariableCredentialsProvider::new()));
    from_env
        .put_object(
            &PutObjectRequest::default()
                .with_bucket(&bucket)
                .with_key(KEY)
                .with_body(RequestBody::from_string(BODY)),
        )
        .await?;
    println!("environment provider stored {} ({} bytes)", KEY, BODY.len());

    // The same keys held by a static provider. A token, when there is one, is the
    // third argument.
    let id = std::env::var("OSS_ACCESS_KEY_ID").unwrap_or_default();
    let secret = std::env::var("OSS_ACCESS_KEY_SECRET").unwrap_or_default();
    let token = std::env::var("OSS_SESSION_TOKEN").unwrap_or_default();
    let provider = StaticCredentialsProvider::new(&id, &secret, &[token.as_str()]);
    let from_static = client_with(Arc::new(provider));
    let mut get = from_static
        .get_object(
            &GetObjectRequest::default()
                .with_bucket(&bucket)
                .with_key(KEY),
        )
        .await?;
    let mut data = Vec::new();
    while let Some(chunk) = get.body_mut().try_next().await? {
        data.extend_from_slice(&chunk);
    }
    if data != BODY.as_bytes() {
        return Err(format!(
            "the static provider read {} bytes, expected {}",
            data.len(),
            BODY.len()
        )
        .into());
    }
    println!(
        "static provider read the same {} bytes, token {}",
        data.len(),
        if token.is_empty() {
            "none"
        } else {
            "from OSS_SESSION_TOKEN"
        }
    );

    // A source that hands back nothing fails in the client: no request is sent, and the
    // error is a ClientError with no request id.
    let empty = client_with(Arc::new(StaticCredentialsProvider::new("", "", &[])));
    match empty
        .get_object(
            &GetObjectRequest::default()
                .with_bucket(&bucket)
                .with_key(KEY),
        )
        .await
    {
        Err(err) => {
            let code = err
                .downcast_ref::<ClientError>()
                .map(|e| e.code())
                .unwrap_or_default();
            if code != "CredentialsException" {
                return Err(format!("empty credentials were reported as: {err}").into());
            }
            println!("empty credentials: the client refused to sign, code {code}");
        }
        Ok(_) => return Err("a request with no keys was sent".into()),
    }

    // Keys that exist but are unknown to the service reach the service, which
    // answers. The error is then a ServiceError with a request id.
    let unknown = client_with(Arc::new(StaticCredentialsProvider::new(
        "OSS_ACCESS_KEY_ID_NOT_ISSUED",
        "the secret that goes with it",
        &[],
    )));
    match unknown
        .get_bucket_info(&GetBucketInfoRequest::default().with_bucket(&bucket))
        .await
    {
        Err(err) => {
            let Some(service) = err.downcast_ref::<ServiceError>() else {
                return Err(format!("unknown keys were reported as a client error: {err}").into());
            };
            if service.status_code() != 403 || service.error_code() != "InvalidAccessKeyId" {
                return Err(format!(
                    "unknown keys were answered with {} {}",
                    service.status_code(),
                    service.error_code()
                )
                .into());
            }
            println!(
                "unknown keys: the service refused, code {} ({})",
                service.error_code(),
                service.headers().get("x-oss-request-id").unwrap_or("")
            );
        }
        Ok(_) => return Err("a request with unknown keys was accepted".into()),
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
