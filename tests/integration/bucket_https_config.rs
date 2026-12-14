// Integration tests for the bucket HTTPS configuration operations: PutBucketHttpsConfig and
// GetBucketHttpsConfig, which manage the TLS versions and the cipher suites a bucket serves.

use std::time::Duration;

use crate::common::*;
use crate::env_config_or_skip;

use alibabacloud_oss_sdk_rust_v2::SignatureVersion;
use alibabacloud_oss_sdk_rust_v2::client::Client;
use alibabacloud_oss_sdk_rust_v2::models::{
    CipherSuite, GetBucketHttpsConfigRequest, HttpsConfiguration, PutBucketHttpsConfigRequest, Tls,
};

fn tls(enable: Option<bool>, versions: &[&str]) -> Tls {
    Tls {
        enable,
        tls_versions: versions.iter().map(|v| (*v).to_string()).collect(),
    }
}

fn cipher(
    enable: Option<bool>,
    strong: Option<bool>,
    custom: &[&str],
    tls13_custom: &[&str],
) -> CipherSuite {
    CipherSuite {
        enable,
        strong_cipher_suite: strong,
        custom_cipher_suites: custom.iter().map(|v| (*v).to_string()).collect(),
        tls13_custom_cipher_suites: tls13_custom.iter().map(|v| (*v).to_string()).collect(),
    }
}

/// Sorted, because the service publishes the written elements in an order of its own and
/// collapses a repeat.
fn sorted(values: &[String]) -> Vec<&str> {
    let mut values: Vec<&str> = values.iter().map(String::as_str).collect();
    values.sort_unstable();
    values
}

/// Writes a configuration, which is the whole point of the request.
async fn put(client: &Client, bucket: &str, configuration: HttpsConfiguration) {
    let result = client
        .put_bucket_https_config(&PutBucketHttpsConfigRequest {
            bucket: Some(bucket.to_string()),
            https_configuration: Some(configuration),
            ..Default::default()
        })
        .await
        .expect("put_bucket_https_config failed");
    assert_eq!(result.status(), 200);
    assert!(result.headers().get("x-oss-request-id").is_some());
}

/// Reads the configuration of `bucket`, or `None` when the bucket carries none yet. A bucket
/// nobody configured refuses the read, the way an unset logging or transfer acceleration
/// configuration does.
async fn try_get(client: &Client, bucket: &str) -> Option<HttpsConfiguration> {
    match client
        .get_bucket_https_config(&GetBucketHttpsConfigRequest {
            bucket: Some(bucket.to_string()),
            ..Default::default()
        })
        .await
    {
        Ok(result) => {
            assert_eq!(result.status(), 200);
            assert!(result.headers().get("x-oss-request-id").is_some());
            Some(
                result
                    .https_configuration
                    .expect("an HttpsConfiguration body"),
            )
        }
        Err(err) => {
            let e = service_error(err.as_ref());
            assert_eq!(e.status_code(), 404);
            assert_eq!(e.error_code(), "NoSuchHttpsConfig");
            assert!(e.ec().is_empty(), "ec {}", e.ec());
            None
        }
    }
}

/// Waits until the published configuration satisfies `ready`, so a test never reads the state
/// a previous PUT has not published yet.
async fn wait_for<F>(client: &Client, bucket: &str, what: &str, ready: F) -> HttpsConfiguration
where
    F: Fn(&HttpsConfiguration) -> bool,
{
    for _ in 0..20 {
        if let Some(configuration) = try_get(client, bucket).await {
            if ready(&configuration) {
                return configuration;
            }
        }
        tokio::time::sleep(Duration::from_millis(500)).await;
    }
    panic!("the HTTPS configuration of {bucket} never settled on {what}");
}

/// Waits until the TLS container carries `enable` and exactly `versions`.
async fn wait_tls(client: &Client, bucket: &str, enable: bool, versions: &[&str]) {
    let expected: Vec<&str> = {
        let mut expected = versions.to_vec();
        expected.sort_unstable();
        expected
    };
    wait_for(client, bucket, &format!("TLS {enable} {versions:?}"), |c| {
        c.tls
            .as_ref()
            .is_some_and(|t| t.enable == Some(enable) && sorted(&t.tls_versions) == expected)
    })
    .await;
}

#[tokio::test]
#[serial_test::serial]
async fn test_put_get_bucket_https_config() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);

    create_bucket(&client, &bucket).await;

    // A bucket nobody configured has no setting to report.
    assert!(try_get(&client, &bucket).await.is_none());

    put(
        &client,
        &bucket,
        HttpsConfiguration {
            tls: Some(tls(Some(true), &["TLSv1.2", "TLSv1.3"])),
            cipher_suite: None,
        },
    )
    .await;
    wait_tls(&client, &bucket, true, &["TLSv1.2", "TLSv1.3"]).await;

    // The answer carries both containers whether or not the write did, so the suite the bucket
    // never named reads back as a disabled container rather than as a missing one.
    let configuration = try_get(&client, &bucket)
        .await
        .expect("the configuration is readable once written");
    assert_eq!(
        configuration.tls.as_ref().and_then(|t| t.enable),
        Some(true)
    );
    let cipher_suite = configuration.cipher_suite.expect("a CipherSuite container");
    assert_eq!(cipher_suite.enable, Some(false));
    assert_eq!(cipher_suite.strong_cipher_suite, Some(false));
    assert!(cipher_suite.custom_cipher_suites.is_empty());
    assert!(cipher_suite.tls13_custom_cipher_suites.is_empty());

    // Turning the management off is a write, and it is how the restriction goes back: there is
    // no Delete for it. The containers stay, so the read keeps answering.
    put(
        &client,
        &bucket,
        HttpsConfiguration {
            tls: Some(tls(Some(false), &[])),
            cipher_suite: None,
        },
    )
    .await;
    wait_tls(&client, &bucket, false, &[]).await;
    let configuration = try_get(&client, &bucket)
        .await
        .expect("the container stays");
    assert!(
        configuration
            .tls
            .as_ref()
            .is_some_and(|t| t.tls_versions.is_empty())
    );
    assert_eq!(
        configuration
            .cipher_suite
            .map(|s| (s.enable, s.strong_cipher_suite)),
        Some((Some(false), Some(false)))
    );

    delete_bucket(&client, &bucket).await;
}

/// The cipher suites are the second container of the same body, and the service is the one
/// that judges the names it is given: an unsupported suite is refused while the accepted set
/// reads back element by element.
#[tokio::test]
#[serial_test::serial]
async fn test_put_bucket_https_config_writes_custom_cipher_suites() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);

    create_bucket(&client, &bucket).await;

    // A cipher suite set is served over the versions the same body names.
    put(
        &client,
        &bucket,
        HttpsConfiguration {
            tls: Some(tls(Some(true), &["TLSv1.2", "TLSv1.3"])),
            cipher_suite: Some(cipher(
                Some(true),
                Some(false),
                &["ECDHE-ECDSA-AES128-GCM-SHA256"],
                &["TLS_AES_128_GCM_SHA256"],
            )),
        },
    )
    .await;
    let configuration = wait_for(&client, &bucket, "custom cipher suites", |c| {
        c.cipher_suite
            .as_ref()
            .is_some_and(|s| s.enable == Some(true) && !s.custom_cipher_suites.is_empty())
    })
    .await;
    let cipher_suite = configuration.cipher_suite.expect("a CipherSuite container");
    assert_eq!(cipher_suite.enable, Some(true));
    assert_eq!(cipher_suite.strong_cipher_suite, Some(false));
    assert_eq!(
        sorted(&cipher_suite.custom_cipher_suites),
        ["ECDHE-ECDSA-AES128-GCM-SHA256"]
    );
    assert_eq!(
        sorted(&cipher_suite.tls13_custom_cipher_suites),
        ["TLS_AES_128_GCM_SHA256"]
    );
    // The two repeated containers keep their own tags, so a TLS 1.3 suite never reads back as
    // a TLS 1.2 one.
    assert_eq!(
        sorted(&configuration.tls.expect("a TLS container").tls_versions),
        ["TLSv1.2", "TLSv1.3"]
    );

    // An unknown suite is refused over the body, and the refused write leaves the accepted set
    // where it was.
    let err = client
        .put_bucket_https_config(&PutBucketHttpsConfigRequest {
            bucket: Some(bucket.clone()),
            https_configuration: Some(HttpsConfiguration {
                tls: Some(tls(Some(true), &["TLSv1.2", "TLSv1.3"])),
                cipher_suite: Some(cipher(Some(true), Some(false), &["NOT-A-SUITE"], &[])),
            }),
            ..Default::default()
        })
        .await
        .expect_err("the service should refuse an unsupported suite");
    let e = service_error(err.as_ref());
    assert_eq!(e.status_code(), 400);
    assert_eq!(e.error_code(), "InvalidBucketHttpsConfigXml");
    assert_eq!(e.ec(), "0045-00000123");

    let configuration = try_get(&client, &bucket)
        .await
        .expect("the configuration is still readable");
    let cipher_suite = configuration.cipher_suite.expect("a CipherSuite container");
    assert_eq!(
        sorted(&cipher_suite.custom_cipher_suites),
        ["ECDHE-ECDSA-AES128-GCM-SHA256"]
    );
    assert_eq!(
        sorted(&cipher_suite.tls13_custom_cipher_suites),
        ["TLS_AES_128_GCM_SHA256"]
    );

    // Switching to the built-in strong set replaces the custom one, since the write carries the
    // whole container.
    put(
        &client,
        &bucket,
        HttpsConfiguration {
            tls: Some(tls(Some(true), &["TLSv1.2", "TLSv1.3"])),
            cipher_suite: Some(cipher(Some(true), Some(true), &[], &[])),
        },
    )
    .await;
    let configuration = wait_for(&client, &bucket, "the strong suite", |c| {
        c.cipher_suite
            .as_ref()
            .is_some_and(|s| s.strong_cipher_suite == Some(true))
    })
    .await;
    let cipher_suite = configuration.cipher_suite.expect("a CipherSuite container");
    assert_eq!(cipher_suite.enable, Some(true));
    assert_eq!(cipher_suite.strong_cipher_suite, Some(true));
    assert!(cipher_suite.custom_cipher_suites.is_empty());
    assert!(cipher_suite.tls13_custom_cipher_suites.is_empty());

    delete_bucket(&client, &bucket).await;
}

/// The SDK describes the shape faithfully and leaves the judgement to the service, so every
/// body the service cannot use comes back as a refusal — and a refused write leaves the bucket
/// as unconfigured as it was.
#[tokio::test]
#[serial_test::serial]
async fn test_put_bucket_https_config_rejects_an_unusable_body() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);

    create_bucket(&client, &bucket).await;

    let cases: Vec<(&str, HttpsConfiguration, &str, &str)> = vec![
        // TLS management on with no version to serve is not a shape the service publishes.
        (
            "a flag without a version",
            HttpsConfiguration {
                tls: Some(tls(Some(true), &[])),
                cipher_suite: None,
            },
            "MalformedXML",
            "",
        ),
        // The flag itself is required once the container is there.
        (
            "a container without the flag",
            HttpsConfiguration {
                tls: Some(Tls::default()),
                cipher_suite: None,
            },
            "InvalidBucketHttpsConfigXml",
            "0045-00000103",
        ),
        // A cipher suite set needs TLS management on, which this body leaves out.
        (
            "cipher suites without TLS",
            HttpsConfiguration {
                tls: None,
                cipher_suite: Some(cipher(Some(true), Some(true), &[], &[])),
            },
            "InvalidBucketHttpsConfigXml",
            "0045-00000125",
        ),
        // With the strong set off, at least one custom suite has to be named.
        (
            "cipher suites with no suite",
            HttpsConfiguration {
                tls: Some(tls(Some(true), &["TLSv1.2"])),
                cipher_suite: Some(cipher(Some(true), None, &[], &[])),
            },
            "InvalidBucketHttpsConfigXml",
            "0045-00000122",
        ),
    ];

    for (label, configuration, code, ec) in cases {
        let err = client
            .put_bucket_https_config(&PutBucketHttpsConfigRequest {
                bucket: Some(bucket.clone()),
                https_configuration: Some(configuration),
                ..Default::default()
            })
            .await
            .expect_err(&format!("the service should refuse {label}"));
        let e = service_error(err.as_ref());
        assert_eq!(e.status_code(), 400, "{label}");
        assert_eq!(e.error_code(), code, "{label}");
        assert_eq!(e.ec(), ec, "{label}");
        assert!(try_get(&client, &bucket).await.is_none(), "{label}");
    }

    // An empty container is a shape the service does accept, and it reads back as the whole
    // setting turned off.
    put(&client, &bucket, HttpsConfiguration::default()).await;
    wait_tls(&client, &bucket, false, &[]).await;
    let configuration = try_get(&client, &bucket)
        .await
        .expect("the configuration is readable once written");
    assert_eq!(
        configuration
            .cipher_suite
            .map(|s| (s.enable, s.strong_cipher_suite)),
        Some((Some(false), Some(false)))
    );

    // The request layer requires the container, so no request reaches the service.
    let err = client
        .put_bucket_https_config(&PutBucketHttpsConfigRequest {
            bucket: Some(bucket.clone()),
            ..Default::default()
        })
        .await
        .expect_err("the configuration is required");
    assert!(err.to_string().contains("https_configuration"), "{err}");

    delete_bucket(&client, &bucket).await;
}

/// The `httpsConfig` subresource only lands in the V1 canonicalized resource when the signer
/// whitelists it.
#[tokio::test]
#[serial_test::serial]
async fn test_bucket_https_config_with_the_v1_signature() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);
    let v1_client = make_client_with_version(
        &cfg,
        &cfg.access_key_id,
        &cfg.access_key_secret,
        SignatureVersion::V1,
    );

    create_bucket(&client, &bucket).await;

    // An unwhitelisted subresource would come back as a signature mismatch rather than as the
    // setting, so both calls passing is what the test is about.
    put(
        &v1_client,
        &bucket,
        HttpsConfiguration {
            tls: Some(tls(Some(true), &["TLSv1.2"])),
            cipher_suite: None,
        },
    )
    .await;
    wait_tls(&v1_client, &bucket, true, &["TLSv1.2"]).await;
    wait_tls(&client, &bucket, true, &["TLSv1.2"]).await;

    delete_bucket(&client, &bucket).await;
}

/// Both operations name the bucket in the host, so a bucket that is not there is refused
/// before the configuration is looked up.
#[tokio::test]
#[serial_test::serial]
async fn test_bucket_https_config_not_exist() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = format!("{}-missing", unique_bucket_name(&cfg.bucket_prefix));

    let err = client
        .get_bucket_https_config(&GetBucketHttpsConfigRequest {
            bucket: Some(bucket.clone()),
            ..Default::default()
        })
        .await
        .expect_err("get_bucket_https_config on a missing bucket should fail");
    let e = service_error(err.as_ref());
    assert_eq!(e.status_code(), 404);
    assert_eq!(e.error_code(), "NoSuchBucket");
    assert_eq!(e.ec(), "0015-00000101");

    let err = client
        .put_bucket_https_config(&PutBucketHttpsConfigRequest {
            bucket: Some(bucket.clone()),
            https_configuration: Some(HttpsConfiguration {
                tls: Some(tls(Some(true), &["TLSv1.2"])),
                cipher_suite: None,
            }),
            ..Default::default()
        })
        .await
        .expect_err("put_bucket_https_config on a missing bucket should fail");
    let e = service_error(err.as_ref());
    assert_eq!(e.status_code(), 404);
    assert_eq!(e.error_code(), "NoSuchBucket");
    assert_eq!(e.ec(), "0015-00000101");
}

#[tokio::test]
#[serial_test::serial]
async fn test_bucket_https_config_invalid_credentials() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);
    let bad_client = make_client(&cfg, "invalid-ak", "invalid-sk");

    create_bucket(&client, &bucket).await;

    let err = bad_client
        .get_bucket_https_config(&GetBucketHttpsConfigRequest {
            bucket: Some(bucket.clone()),
            ..Default::default()
        })
        .await
        .expect_err("get_bucket_https_config with invalid credentials should fail");
    let e = service_error(err.as_ref());
    assert_eq!(e.status_code(), 403);
    assert_eq!(e.error_code(), "InvalidAccessKeyId");

    let err = bad_client
        .put_bucket_https_config(&PutBucketHttpsConfigRequest {
            bucket: Some(bucket.clone()),
            https_configuration: Some(HttpsConfiguration {
                tls: Some(tls(Some(true), &["TLSv1.2"])),
                cipher_suite: None,
            }),
            ..Default::default()
        })
        .await
        .expect_err("put_bucket_https_config with invalid credentials should fail");
    let e = service_error(err.as_ref());
    assert_eq!(e.status_code(), 403);
    assert_eq!(e.error_code(), "InvalidAccessKeyId");

    // The refused write left the bucket unconfigured.
    assert!(try_get(&client, &bucket).await.is_none());
    delete_bucket(&client, &bucket).await;
}
