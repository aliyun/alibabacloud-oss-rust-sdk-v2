//! Demonstrates: an external command supplies the keys, and what its output has to look like.
//!
//! Run: cargo run --bin process_credentials -- --region <region> --bucket <bucket>

use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use alibabacloud_oss_v2::ClientError;
use alibabacloud_oss_v2::RequestBody;
use alibabacloud_oss_v2::client::Client;
use alibabacloud_oss_v2::config::Config;
use alibabacloud_oss_v2::credential::{
    CredentialsProvider, EnvironmentVariableCredentialsProvider, ProcessCredentialsProvider,
    new_process_credentials_fetcher_provider,
};
use alibabacloud_oss_v2::models::{HeadObjectRequest, PutObjectRequest};

const KEY: &str = "samples/credentials/process.txt";
const BODY: &[u8] = b"Keys printed by a command.\n";
const ROUNDS: usize = 3;

type SampleError = Box<dyn std::error::Error + Send + Sync>;

/// A command that counts its own runs in `counter`, then prints credentials read from
/// the environment. The provider runs it under `sh -c`.
fn command(counter: &Path) -> Result<String, SampleError> {
    let path = counter.to_str().ok_or("the temporary path is not UTF-8")?;
    let path = path.replace('\'', "'\\''");
    Ok(format!(
        r#"printf '%s\n' run >>'{path}'
printf '{{"AccessKeyId":"%s","AccessKeySecret":"%s","SecurityToken":"%s"}}' \
    "$OSS_ACCESS_KEY_ID" "$OSS_ACCESS_KEY_SECRET" "${{OSS_SESSION_TOKEN:-}}""#,
    ))
}

/// The lines the marker file holds, which is how often the command ran.
fn runs(counter: &Path) -> Result<usize, SampleError> {
    Ok(std::fs::read_to_string(counter)?.lines().count())
}

/// Runs one call through a command that must not produce usable credentials, and hands
/// back the client error code with its cause.
async fn refused_call(
    config: &Config,
    bucket: &str,
    command: &str,
) -> Result<(String, String), SampleError> {
    let client = client_with(
        config,
        Arc::new(ProcessCredentialsProvider::new(command, None)),
    )?;
    match client
        .head_object(
            &HeadObjectRequest::default()
                .with_bucket(bucket)
                .with_key(KEY),
        )
        .await
    {
        Ok(_) => Err(format!("the call was signed by: {command}").into()),
        Err(err) => {
            let Some(client_err) = err.downcast_ref::<ClientError>() else {
                return Err(format!("the call failed after it was sent: {err}").into());
            };
            let cause = std::error::Error::source(client_err)
                .map(|e| e.to_string())
                .unwrap_or_default();
            Ok((client_err.code().to_string(), cause))
        }
    }
}

/// Reads the object through `client`, judging the read.
async fn read_once(client: &Client, bucket: &str) -> Result<(), SampleError> {
    let head = client
        .head_object(
            &HeadObjectRequest::default()
                .with_bucket(bucket)
                .with_key(KEY),
        )
        .await?;
    if head.content_length() != BODY.len() as i64 {
        return Err(format!(
            "{} reads back {} bytes, expected {}",
            KEY,
            head.content_length(),
            BODY.len()
        )
        .into());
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

    let counter = tempfile::NamedTempFile::new()?;
    let command = command(counter.path())?;

    // The object the calls below read, stored by the ordinary client.
    client_with(
        &config,
        Arc::new(EnvironmentVariableCredentialsProvider::new()),
    )?
    .put_object(
        &PutObjectRequest::default()
            .with_bucket(&bucket)
            .with_key(KEY)
            .with_body(RequestBody::from_bytes(BODY)),
    )
    .await?;
    println!("the environment client stored {}", KEY);

    // A command is run every time a request is signed.
    let client = client_with(
        &config,
        Arc::new(ProcessCredentialsProvider::new(&command, None)),
    )?;
    for _ in 0..ROUNDS {
        read_once(&client, &bucket).await?;
    }
    let count = runs(counter.path())?;
    if count != ROUNDS {
        return Err(format!("the command ran {count} times for {ROUNDS} calls").into());
    }
    println!("the process provider ran the command {count} times for {ROUNDS} calls");

    // Output that is not credentials fails before the request leaves. The third field is
    // text the reported cause carries, and an empty one accepts whatever the decoder said.
    for (label, shell, wanted) in [
        ("output is not json", r#"printf 'not json at all'"#, ""),
        (
            "output holds no keys",
            r#"printf '%s' '{}'"#,
            "Missing AccessKeyId",
        ),
        (
            "the command fails",
            r#"printf 'x'; exit 7"#,
            "exit status: 7",
        ),
    ] {
        let (code, cause) = refused_call(&config, &bucket, shell).await?;
        if code != "CredentialsFetchException" || cause.is_empty() || !cause.contains(wanted) {
            return Err(format!("{label}: reported as {code}, {cause}").into());
        }
        println!("{label}: {code}, {cause}");
    }

    // The cached variant runs the command once and keeps the result while it is valid.
    let provider = new_process_credentials_fetcher_provider(
        &command,
        None,
        Some(Duration::from_secs(120)),
        None,
    );
    let client = client_with(&config, Arc::new(provider))?;
    for _ in 0..ROUNDS {
        read_once(&client, &bucket).await?;
    }
    let count = runs(counter.path())?;
    if count != ROUNDS + 1 {
        return Err(format!(
            "the cached provider brought the total to {count} runs, expected {}",
            ROUNDS + 1
        )
        .into());
    }
    println!(
        "the cached process provider answered {ROUNDS} calls with run {}",
        count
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

fn client_with(
    config: &Config,
    provider: Arc<dyn CredentialsProvider>,
) -> Result<Client, SampleError> {
    Client::new(&config.clone().with_credentials_provider(provider))
}
