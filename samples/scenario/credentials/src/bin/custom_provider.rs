//! Demonstrates: a type of your own hands over the keys, and a cache in front of it keeps it off the hot path.
//!
//! Run: cargo run --bin custom_provider -- --region <region> --bucket <bucket>

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use alibabacloud_oss_v2::RequestBody;
use alibabacloud_oss_v2::client::Client;
use alibabacloud_oss_v2::config::Config;
use alibabacloud_oss_v2::credential::{
    Credentials, CredentialsFetcher, CredentialsFetcherProvider, CredentialsProvider,
    EnvironmentVariableCredentialsProvider,
};
use alibabacloud_oss_v2::models::{HeadObjectRequest, PutObjectRequest};
use chrono::{DateTime, Utc};

const KEY: &str = "samples/credentials/custom.txt";
const BODY: &[u8] = b"Keys from a provider of one's own.\n";
const ROUNDS: usize = 3;

type SampleError = Box<dyn std::error::Error + Send + Sync>;

/// How long the credentials a read returns are meant to last.
enum Life {
    /// No Expiration at all: long-term keys.
    NoExpiry,
    /// Temporary keys that are still good for an hour.
    Later,
    /// Temporary keys whose Expiration has passed.
    Past,
}

/// Keys kept by the application, counted for the samples to see how often the SDK
/// comes asking.
struct Vault {
    id: String,
    secret: String,
    token: String,
    life: Life,
    reads: AtomicUsize,
}

impl Vault {
    fn new(id: &str, secret: &str, token: &str, life: Life) -> Arc<Self> {
        Arc::new(Self {
            id: id.to_string(),
            secret: secret.to_string(),
            token: token.to_string(),
            life,
            reads: AtomicUsize::new(0),
        })
    }

    fn reads(&self) -> usize {
        self.reads.load(Ordering::SeqCst)
    }
}

#[async_trait::async_trait]
impl CredentialsProvider for Vault {
    async fn get_credentials(&self) -> Result<Credentials, SampleError> {
        let reads = self.reads.fetch_add(1, Ordering::SeqCst);
        let now = Utc::now().timestamp();
        let expires = match self.life {
            Life::NoExpiry => None,
            Life::Later => DateTime::from_timestamp(now + 3600, 0),
            Life::Past => DateTime::from_timestamp(now - 3600, 0),
        };
        println!("  vault read {}, expiration {:?}", reads + 1, expires);
        Ok(Credentials {
            access_key_id: self.id.clone(),
            access_key_secret: self.secret.clone(),
            security_token: self.token.clone(),
            expires,
        })
    }
}

#[async_trait::async_trait]
impl CredentialsFetcher for Vault {
    async fn fetch(&self) -> Result<Credentials, SampleError> {
        self.get_credentials().await
    }
}

/// Reads the object `ROUNDS` times through `client`, judging every read.
async fn read_rounds(client: &Client, bucket: &str) -> Result<(), SampleError> {
    for _ in 0..ROUNDS {
        let head = client
            .head_object(
                &HeadObjectRequest::default()
                    .with_bucket(bucket)
                    .with_key(KEY),
            )
            .await?;
        if head.content_length() != BODY.len() as i64 {
            return Err(format!(
                "the object reads back {} bytes, expected {}",
                head.content_length(),
                BODY.len()
            )
            .into());
        }
    }
    Ok(())
}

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
    let id = std::env::var("OSS_ACCESS_KEY_ID").unwrap_or_default();
    let secret = std::env::var("OSS_ACCESS_KEY_SECRET").unwrap_or_default();
    let token = std::env::var("OSS_SESSION_TOKEN").unwrap_or_default();

    client_with(Arc::new(EnvironmentVariableCredentialsProvider::new()))
        .put_object(
            &PutObjectRequest::default()
                .with_bucket(&bucket)
                .with_key(KEY)
                .with_body(RequestBody::from_bytes(BODY)),
        )
        .await?;
    println!("the environment client stored {}", KEY);

    // A provider is consulted for every signing attempt, which puts its cost on the
    // cost of a request.
    let vault = Vault::new(&id, &secret, &token, Life::NoExpiry);
    read_rounds(&client_with(vault.clone()), &bucket).await?;
    if vault.reads() != ROUNDS {
        return Err(format!(
            "the vault was read {} times for {} calls",
            vault.reads(),
            ROUNDS
        )
        .into());
    }
    println!(
        "a provider of one's own is read on every call: {} reads for {} calls",
        vault.reads(),
        ROUNDS
    );

    // The same vault behind the cache the SDK ships: one read covers the calls that
    // follow, while the credentials still have time left.
    let vault = Vault::new(&id, &secret, &token, Life::Later);
    let cached = CredentialsFetcherProvider::new(
        vault.clone() as Arc<dyn CredentialsFetcher + Send + Sync>,
        |options| {
            options.refresh_duration = Duration::from_secs(120);
            options.expired_factor = 0.8;
        },
    );
    read_rounds(&client_with(Arc::new(cached)), &bucket).await?;
    if vault.reads() != 1 {
        return Err(format!(
            "the cached vault was read {} times, expected one read for {} calls",
            vault.reads(),
            ROUNDS
        )
        .into());
    }
    println!(
        "the vault behind the cached provider: {} read for {} calls",
        vault.reads(),
        ROUNDS
    );

    // Expiration is a rule the cache applies on its own. Keys past it are read again
    // for every call, and the calls still go through: the service never sees the field.
    let vault = Vault::new(&id, &secret, &token, Life::Past);
    let cached = CredentialsFetcherProvider::new(
        vault.clone() as Arc<dyn CredentialsFetcher + Send + Sync>,
        |options| {
            options.refresh_duration = Duration::from_secs(120);
            options.expired_factor = 0.8;
        },
    );
    read_rounds(&client_with(Arc::new(cached)), &bucket).await?;
    if vault.reads() != ROUNDS {
        return Err(format!(
            "expired credentials were read {} times, expected one read per call",
            vault.reads()
        )
        .into());
    }
    println!(
        "credentials past their Expiration: {} reads for {} calls",
        vault.reads(),
        ROUNDS
    );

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
