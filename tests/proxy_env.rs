//! Reads of the proxy settings in the environment.
//!
//! A transport reads these variables while it is built, and a proxy named here would
//! carry the requests of any test that runs at the same time. Tests in another target
//! run in another process, which is where these belong.

use alibabacloud_oss_v2::transport::{
    HttpTransport, RequestMessage, RequestOptions, ReqwestHttpTransport, ResponseBody,
    TransportConfig,
};
use http::StatusCode;

/// Environment variables a test writes, put back when the guard drops.
struct ScopedProxyEnv {
    saved: Vec<(&'static str, Option<std::ffi::OsString>)>,
}

impl ScopedProxyEnv {
    /// Points the environment proxy at `proxy` and clears the exclusion list. A loopback
    /// target would otherwise have a reason to skip the proxy.
    fn pointing_to(proxy: &str) -> Self {
        // Serialized tests keep the environment free of another reader while these
        // writes stand.
        let vars = [("ALL_PROXY", proxy), ("NO_PROXY", ""), ("no_proxy", "")];
        let saved = unsafe {
            vars.iter()
                .map(|(name, value)| {
                    let previous = std::env::var_os(name);
                    std::env::set_var(name, value);
                    (*name, previous)
                })
                .collect()
        };
        Self { saved }
    }
}

impl Drop for ScopedProxyEnv {
    fn drop(&mut self) {
        unsafe {
            for (name, previous) in &self.saved {
                match previous {
                    Some(value) => std::env::set_var(name, value),
                    None => std::env::remove_var(name),
                }
            }
        }
    }
}

/// A proxy from the environment carries the request when `use_env_proxy` is on.
#[tokio::test]
#[serial_test::serial]
async fn send_uses_the_environment_proxy() {
    let mut proxy = mockito::Server::new_async().await;
    let mut target = mockito::Server::new_async().await;
    let through_proxy = proxy
        .mock("GET", "/key")
        .with_status(200)
        .with_body("via proxy")
        .expect(1)
        .create_async()
        .await;
    let direct = target.mock("GET", "/key").expect(0).create_async().await;

    let _env = ScopedProxyEnv::pointing_to(&proxy.url());
    let transport = ReqwestHttpTransport::from_config(&TransportConfig {
        use_env_proxy: Some(true),
        ..Default::default()
    })
    .expect("transport from the config");
    let mut request = RequestMessage::new(http::Method::GET, format!("{}/key", target.url()));

    let response = transport
        .send(&mut request, &RequestOptions::default())
        .await
        .expect("the request is sent");
    assert_eq!(response.status, StatusCode::OK);
    through_proxy.assert();
    direct.assert();
}

/// `use_env_proxy(false)` sends direct even with a proxy in the environment.
#[tokio::test]
#[serial_test::serial]
async fn send_ignores_the_environment_proxy_when_disabled() {
    let mut proxy = mockito::Server::new_async().await;
    let mut target = mockito::Server::new_async().await;
    let through_proxy = proxy.mock("GET", "/key").expect(0).create_async().await;
    let direct = target
        .mock("GET", "/key")
        .with_status(200)
        .with_body("direct")
        .expect(1)
        .create_async()
        .await;

    let _env = ScopedProxyEnv::pointing_to(&proxy.url());
    let transport = ReqwestHttpTransport::from_config(&TransportConfig {
        use_env_proxy: Some(false),
        ..Default::default()
    })
    .expect("transport from the config");
    let mut request = RequestMessage::new(http::Method::GET, format!("{}/key", target.url()));

    let response = transport
        .send(&mut request, &RequestOptions::default())
        .await
        .expect("the request is sent");
    match response.body {
        ResponseBody::Buffered(bytes) => assert_eq!(bytes, bytes::Bytes::from_static(b"direct")),
        ResponseBody::Stream(_) => panic!("the body was streamed"),
    }
    through_proxy.assert();
    direct.assert();
}

/// A proxy the environment names is read when `use_env_proxy` is left unset.
#[tokio::test]
#[serial_test::serial]
async fn send_uses_the_environment_proxy_when_unset() {
    let mut proxy = mockito::Server::new_async().await;
    let mut target = mockito::Server::new_async().await;
    let through_proxy = proxy
        .mock("GET", "/key")
        .with_status(200)
        .with_body("via proxy")
        .expect(1)
        .create_async()
        .await;
    let direct = target.mock("GET", "/key").expect(0).create_async().await;

    let _env = ScopedProxyEnv::pointing_to(&proxy.url());
    let transport = ReqwestHttpTransport::from_config(&TransportConfig {
        use_env_proxy: None,
        ..Default::default()
    })
    .expect("transport from the config");
    let mut request = RequestMessage::new(http::Method::GET, format!("{}/key", target.url()));

    let response = transport
        .send(&mut request, &RequestOptions::default())
        .await
        .expect("the request is sent");
    assert_eq!(response.status, StatusCode::OK);
    through_proxy.assert();
    direct.assert();
}

/// A proxy the environment names still applies when `all_proxy` is configured, and the
/// configured one wins.
#[tokio::test]
#[serial_test::serial]
async fn configured_proxy_overrides_the_environment() {
    let mut configured = mockito::Server::new_async().await;
    let mut from_env = mockito::Server::new_async().await;
    let target = mockito::Server::new_async().await;
    let through_configured = configured
        .mock("GET", "/key")
        .with_status(200)
        .with_body("via configured proxy")
        .expect(1)
        .create_async()
        .await;
    let through_env = from_env.mock("GET", "/key").expect(0).create_async().await;

    let _env = ScopedProxyEnv::pointing_to(&from_env.url());
    let transport = ReqwestHttpTransport::from_config(&TransportConfig {
        all_proxy: Some(configured.url()),
        use_env_proxy: Some(true),
        ..Default::default()
    })
    .expect("transport from the config");
    let mut request = RequestMessage::new(http::Method::GET, format!("{}/key", target.url()));

    let response = transport
        .send(&mut request, &RequestOptions::default())
        .await
        .expect("the request is sent");
    assert_eq!(response.status, StatusCode::OK);
    through_configured.assert();
    through_env.assert();
}
