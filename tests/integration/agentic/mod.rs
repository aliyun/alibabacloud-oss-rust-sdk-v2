//! Real-machine tests for the agentic bucket interfaces.
//!
//! The suite keeps one bucket under a fixed name for the cases that read and write
//! configuration on a bucket, and creates a bucket of its own for the cases that create,
//! disable or release one. A shared bucket outlives the run and the next run reads it back;
//! a private one is disabled in teardown.
//!
//! The prefix-filtered reaper runs once per process, before the first create, and again in
//! teardown: it empties the bucket spaces of a disabled bucket and asks for its release
//! once. The service confirms deletion readiness after the run has ended, and the reaper of a
//! later run takes the bucket. The account caps agentic buckets at ten.
//!
//! A short bucket name expands to `{bucket}-{account_id}-{region}-{suffix}`. This group
//! needs an account id on top of what `env_config_or_skip!` requires, and
//! `agentic_env_or_skip!` guards both.
#![allow(dead_code)]

mod attribute;
mod basic;
mod lifecycle;
mod misc;
mod server_errors;
mod space;

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use alibabacloud_oss_sdk_rust_v2::agentic::{
    AgenticBucketClient, AgenticBucketStatus, BucketSpaceHelper, CreateAgenticBucketConfiguration,
    CreateAgenticBucketRequest, DeleteAgenticBucketRequest, GetAgenticBucketRequest,
    ListAgenticBucketsRequest, ListBucketSpacesRequest, PutAgenticBucketStatusRequest,
    new_bucket_space_client,
};
use alibabacloud_oss_sdk_rust_v2::client::Client;
use alibabacloud_oss_sdk_rust_v2::config::Config;
use alibabacloud_oss_sdk_rust_v2::credential::StaticCredentialsProvider;
use alibabacloud_oss_sdk_rust_v2::models::{
    DeleteBucketRequest, DeleteObjectRequest, ListObjectsV2Request,
};
use alibabacloud_oss_sdk_rust_v2::paginator::Paginator;
use tokio::sync::OnceCell;

/// The tail an agentic bucket name resolves with, and the one a bucket space of it uses.
pub const AGENTIC_SUFFIX: &str = "ab-apsr";
pub const SPACE_SUFFIX: &str = "bs-apsr";

/// The marker the suite's one shared bucket carries after its name prefix.
const SHARED_MARKER: &str = "sh";

/// Reads the environment for an agentic test, or reports that it cannot run.
pub fn load_agentic_env() -> Option<AgenticEnv> {
    let cfg = crate::common::load_env_config()?;
    if cfg.account_id.is_empty() {
        return None;
    }
    let prefix = bucket_name_prefix(&cfg.bucket_prefix);
    let config = Config::default()
        .with_endpoint(&cfg.endpoint)
        .with_region(&cfg.region)
        .with_account_id(&cfg.account_id)
        .with_credentials_provider(Arc::new(StaticCredentialsProvider::new(
            &cfg.access_key_id,
            &cfg.access_key_secret,
            &[],
        )));
    Some(AgenticEnv {
        config,
        account_id: cfg.account_id,
        region: cfg.region,
        prefix,
    })
}

/// Reads the environment of an agentic test, skipping it when the account id that a short
/// name expands with is absent, the way `env_config_or_skip!` skips on the keys.
#[macro_export]
macro_rules! agentic_env_or_skip {
    () => {
        match $crate::agentic::load_agentic_env() {
            Some(env) => env,
            None => {
                eprintln!(
                    "OSS_TEST_* variables, OSS_TEST_ACCOUNT_ID among them, are not set. \
                     Skipping test."
                );
                return;
            }
        }
    };
}

/// The agentic suite's view of the environment: the configuration its clients are built
/// from, plus the parts a short name expands with.
pub struct AgenticEnv {
    pub config: Config,
    pub account_id: String,
    pub region: String,
    prefix: String,
}

impl AgenticEnv {
    /// The client that addresses agentic buckets by short name.
    pub fn client(&self) -> AgenticBucketClient {
        AgenticBucketClient::new(&self.config).expect("agentic bucket client")
    }

    /// The same client with credentials the service does not accept.
    pub fn client_with_invalid_credentials(&self) -> AgenticBucketClient {
        let config = self.config.clone().with_credentials_provider(Arc::new(
            StaticCredentialsProvider::new("invalid-ak", "invalid-sk", &[]),
        ));
        AgenticBucketClient::new(&config).expect("agentic bucket client")
    }

    /// The client that puts the resolved name in the request path instead of in the
    /// leftmost host label.
    pub fn client_path_style(&self) -> AgenticBucketClient {
        let config = self.config.clone().with_use_path_style(true);
        AgenticBucketClient::new(&config).expect("path-style agentic bucket client")
    }

    /// The client that addresses the bucket spaces of an agentic bucket.
    pub fn space_client(&self) -> Client {
        new_bucket_space_client(&self.config).expect("bucket space client")
    }

    /// The bucket space client addressing path-style.
    pub fn space_client_path_style(&self) -> Client {
        let config = self.config.clone().with_use_path_style(true);
        new_bucket_space_client(&config).expect("path-style bucket space client")
    }

    /// A client that knows nothing about agentic names, which reaches a space through the
    /// full name `BucketSpaceHelper` builds.
    pub fn plain_client(&self) -> Client {
        Client::new(&self.config).expect("plain client")
    }

    /// The name builder a plain client addresses a space with.
    pub fn space_helper(&self) -> BucketSpaceHelper {
        BucketSpaceHelper::new(&self.config)
    }

    /// The prefix this suite's buckets carry; the `"ab"` marker inside it is what the
    /// reaper filters on.
    pub fn bucket_prefix(&self) -> &str {
        &self.prefix
    }

    /// A bucket name of this run.
    pub fn bucket_name(&self) -> String {
        format!("{}{}", self.prefix, rand_str(5))
    }

    /// The name of the bucket this suite's cases share; the same one in every run.
    pub fn shared_bucket_name(&self) -> String {
        format!("{}{}", self.prefix, SHARED_MARKER)
    }

    /// Resolves a short name to the physical name the service stores.
    pub fn full_name(&self, bucket: &str, suffix: &str) -> String {
        format!("{bucket}{}", self.name_tail(suffix))
    }

    /// Strips the resolved tail, leaving the short name a client can expand again.
    pub fn short_name(&self, name: &str, suffix: &str) -> String {
        name.strip_suffix(&self.name_tail(suffix))
            .unwrap_or(name)
            .to_string()
    }

    /// The part a client appends to a short name.
    fn name_tail(&self, suffix: &str) -> String {
        format!("-{}-{}-{suffix}", self.account_id, self.region)
    }
}

/// Whether this process has swept the disabled leftovers of earlier runs already.
static REAPED: AtomicBool = AtomicBool::new(false);

/// The bucket this suite's cases share, created by the first one that asks for it and read
/// back from the run before it whenever that one left it in place.
pub async fn shared_bucket(env: &AgenticEnv) -> String {
    static SHARED: OnceCell<String> = OnceCell::const_new();

    SHARED
        .get_or_init(|| async {
            sweep_once(env).await;
            let bucket = env.shared_bucket_name();
            let client = env.client();
            let created = client
                .create_agentic_bucket(&CreateAgenticBucketRequest {
                    bucket: Some(bucket.clone()),
                    ..Default::default()
                })
                .await;
            let Err(create_err) = created else {
                return bucket;
            };

            // The read reports whether the name already belongs to this suite.
            let info = client
                .get_agentic_bucket(&GetAgenticBucketRequest {
                    bucket: Some(bucket.clone()),
                    ..Default::default()
                })
                .await
                .unwrap_or_else(|err| {
                    panic!("create_agentic_bucket({bucket}) failed: {create_err}; {err}")
                });
            if info
                .agentic_bucket_info
                .as_ref()
                .and_then(|body| body.status.as_deref())
                == Some("Disabled")
            {
                let _ = client
                    .put_agentic_bucket_status(&PutAgenticBucketStatusRequest {
                        bucket: Some(bucket.clone()),
                        agentic_bucket_status: Some(AgenticBucketStatus {
                            status: Some("Enabled".to_string()),
                        }),
                        ..Default::default()
                    })
                    .await;
            }
            bucket
        })
        .await
        .clone()
}

/// Creates a bucket of this run and returns its short name.
pub async fn create_bucket(env: &AgenticEnv) -> String {
    create_bucket_with(env, None).await
}

/// Creates a bucket of this run with the given configuration and returns its short name.
pub async fn create_bucket_with(
    env: &AgenticEnv,
    configuration: Option<CreateAgenticBucketConfiguration>,
) -> String {
    sweep_once(env).await;
    let bucket = env.bucket_name();
    let result = env
        .client()
        .create_agentic_bucket(&CreateAgenticBucketRequest {
            bucket: Some(bucket.clone()),
            create_agentic_bucket_configuration: configuration,
            ..Default::default()
        })
        .await
        .unwrap_or_else(|err| panic!("create_agentic_bucket({bucket}) failed: {err}"));
    assert_eq!(result.status(), 200);
    bucket
}

/// Sweeps the disabled leftovers of earlier runs once per process, before the first create
/// of this run.
async fn sweep_once(env: &AgenticEnv) {
    if !REAPED.swap(true, Ordering::Relaxed) {
        reap_disabled(env).await;
    }
}

/// The teardown of a bucket this run owns: disable it, then run the reaper over the disabled
/// buckets of this prefix, which covers the ones earlier runs left.
pub async fn disable_and_reap(env: &AgenticEnv, bucket: &str) {
    let _ = env
        .client()
        .put_agentic_bucket_status(&PutAgenticBucketStatusRequest {
            bucket: Some(bucket.to_string()),
            agentic_bucket_status: Some(AgenticBucketStatus {
                status: Some("Disabled".to_string()),
            }),
            ..Default::default()
        })
        .await;
    reap_disabled(env).await;
}

/// Deletes the leftover buckets of earlier runs that carry this suite's prefix and are
/// already `Disabled`, emptying their bucket spaces first. Best-effort: every error is
/// swallowed.
pub async fn reap_disabled(env: &AgenticEnv) {
    let client = env.client();
    let mut paginator = client.paginator(ListAgenticBucketsRequest {
        ..Default::default()
    });

    while paginator.has_next() {
        let Ok(page) = paginator.next_page().await else {
            break;
        };
        for summary in page.agentic_buckets() {
            let Some(name) = summary.name.as_deref() else {
                continue;
            };
            if !name.starts_with(env.bucket_prefix()) {
                continue;
            }
            let bucket = env.short_name(name, AGENTIC_SUFFIX);
            // The list summary carries no status; read the bucket. Only a Disabled one
            // is reclaimed.
            let Ok(info) = client
                .get_agentic_bucket(&GetAgenticBucketRequest {
                    bucket: Some(bucket.clone()),
                    ..Default::default()
                })
                .await
            else {
                continue;
            };
            let disabled = info
                .agentic_bucket_info
                .as_ref()
                .and_then(|body| body.status.as_deref())
                == Some("Disabled");
            if !disabled {
                continue;
            }
            reap_bucket_spaces(env, &bucket).await;
            let _ = client
                .delete_agentic_bucket(&DeleteAgenticBucketRequest {
                    bucket: Some(bucket),
                    ..Default::default()
                })
                .await;
        }
    }
}

/// Empties and deletes every bucket space of a Disabled agentic bucket. Best-effort: every
/// error is swallowed.
pub async fn reap_bucket_spaces(env: &AgenticEnv, bucket: &str) {
    let client = env.client();
    let space_client = env.space_client();

    let mut paginator = client.paginator(ListBucketSpacesRequest {
        bucket: Some(bucket.to_string()),
        ..Default::default()
    });
    while paginator.has_next() {
        let Ok(page) = paginator.next_page().await else {
            break;
        };
        for space in page.bucket_spaces() {
            let Some(name) = space.name.as_deref() else {
                continue;
            };
            let space_name = env.short_name(name, SPACE_SUFFIX);

            let mut token: Option<String> = None;
            loop {
                let Ok(list) = space_client
                    .list_objects_v2(&ListObjectsV2Request {
                        bucket: Some(space_name.clone()),
                        continuation_token: token.clone(),
                        ..Default::default()
                    })
                    .await
                else {
                    break;
                };
                for object in list.contents() {
                    let _ = space_client
                        .delete_object(&DeleteObjectRequest {
                            bucket: Some(space_name.clone()),
                            key: object.key.clone(),
                            ..Default::default()
                        })
                        .await;
                }
                if !list.is_truncated() {
                    break;
                }
                token = Some(list.next_continuation_token().to_string());
            }

            let _ = space_client
                .delete_bucket(&DeleteBucketRequest {
                    bucket: Some(space_name),
                    ..Default::default()
                })
                .await;
        }
    }
}

/// Whether `err` is the service saying that path-style addressing is not allowed on this
/// endpoint.
pub fn is_second_level_domain_forbidden(err: &(dyn std::error::Error + 'static)) -> bool {
    use alibabacloud_oss_sdk_rust_v2::ServiceError;

    err.downcast_ref::<ServiceError>()
        .is_some_and(|e| e.error_code() == "SecondLevelDomainForbidden")
}

/// Builds the DNS-safe name prefix out of the configured bucket prefix.
///
/// The prefix plus its random part stays within 23 characters; the resolved name is a
/// DNS host label capped at 63, and the account id, the region, the separators and the
/// `-ab-apsr` tail take the rest.
fn bucket_name_prefix(env_prefix: &str) -> String {
    let sanitized: String = env_prefix
        .to_lowercase()
        .chars()
        .map(|c| {
            if c.is_ascii_lowercase() || c.is_ascii_digit() {
                c
            } else {
                '-'
            }
        })
        .collect();
    let head = sanitized.trim_matches('-');
    let keep = head.len().min(13);
    format!("{}rs-ab", &head[..keep])
}

/// A name suffix of `n` lowercase letters.
fn rand_str(n: usize) -> String {
    const LETTERS: &[u8] = b"abcdefghijklmnopqrstuvwxyz";
    static SEQ: AtomicU64 = AtomicU64::new(0);

    // Seeded from the clock and from a call counter, then advanced by a linear
    // congruential step.
    let clock = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(0);
    let mut state = clock.wrapping_add(SEQ.fetch_add(1, Ordering::Relaxed) << 32);
    (0..n)
        .map(|_| {
            state = state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            LETTERS[((state >> 33) % 26) as usize] as char
        })
        .collect()
}
