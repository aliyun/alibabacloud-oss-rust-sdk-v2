// Integration tests for signing functionality

use alibabacloud_oss_sdk_rust_v2::credential::{
    Credentials, CredentialsProvider, StaticCredentialsProvider,
};
use alibabacloud_oss_sdk_rust_v2::signer::{Signer, SignerV4, SigningContext};
use alibabacloud_oss_sdk_rust_v2::transport::RequestMessage;
use chrono::DateTime;
use http::Method;

fn request(method: Method, url: &str) -> RequestMessage {
    RequestMessage::new(method, url.to_string())
}

/// The keys of the query part of a URL string, in order.
fn query_keys(url: &str) -> Vec<&str> {
    url.split_once('?')
        .map(|(_, query)| {
            query
                .split('&')
                .map(|pair| pair.split('=').next().unwrap_or(pair))
                .collect()
        })
        .unwrap_or_default()
}

#[tokio::test]
async fn test_signer_v4_basic_auth_header() {
    let credentials_provider = StaticCredentialsProvider::new("ak", "sk", &[]);
    let credentials = credentials_provider.get_credentials().await.unwrap();

    let mut req = request(
        Method::GET,
        "https://bucket.oss-cn-hangzhou.aliyuncs.com/object.txt",
    );

    let mut sign_ctx = SigningContext {
        bucket: Some("bucket".to_string()),
        key: Some("object.txt".to_string()),
        credentials: Some(credentials),
        region: Some("cn-hangzhou".to_string()),
        product: Some("oss".to_string()),
        time: Some(DateTime::from_timestamp(1702784856, 0).unwrap()),
        ..Default::default()
    };

    let signer = SignerV4;
    let result = signer.sign(&mut sign_ctx, &mut req);

    assert!(result.is_ok());

    // Check that authorization header was added
    let auth_value = req.header("Authorization").unwrap();
    assert!(auth_value.starts_with("OSS4-HMAC-SHA256"));
}

#[tokio::test]
async fn test_signer_v4_with_security_token() {
    let credentials_provider = StaticCredentialsProvider::new("ak", "sk", &["token"]);
    let credentials = credentials_provider.get_credentials().await.unwrap();

    let mut req = request(
        Method::PUT,
        "https://bucket.oss-cn-beijing.aliyuncs.com/test.txt",
    );

    let mut sign_ctx = SigningContext {
        bucket: Some("bucket".to_string()),
        key: Some("test.txt".to_string()),
        credentials: Some(credentials),
        region: Some("cn-beijing".to_string()),
        product: Some("oss".to_string()),
        time: Some(DateTime::from_timestamp(1702784856, 0).unwrap()),
        ..Default::default()
    };

    let signer = SignerV4;
    let result = signer.sign(&mut sign_ctx, &mut req);

    assert!(result.is_ok());

    // Check security token header
    assert_eq!(req.header("x-oss-security-token"), Some("token"));
}

#[tokio::test]
async fn test_signer_v4_missing_credentials() {
    let mut req = request(Method::GET, "https://bucket.oss-cn-hangzhou.aliyuncs.com/");

    let mut sign_ctx = SigningContext {
        bucket: Some("bucket".to_string()),
        credentials: None,
        ..Default::default()
    };

    let signer = SignerV4;
    let result = signer.sign(&mut sign_ctx, &mut req);

    assert!(result.is_err());
    assert!(result.unwrap_err().to_string().contains("Credentials"));
}

#[tokio::test]
async fn test_signer_v4_query_string_authentication() {
    let credentials_provider = StaticCredentialsProvider::new("ak", "sk", &[]);
    let credentials = credentials_provider.get_credentials().await.unwrap();

    let mut req = request(
        Method::GET,
        "https://bucket.oss-cn-hangzhou.aliyuncs.com/object.txt?param1=value1",
    );

    let sign_time = DateTime::from_timestamp(1702781677, 0).unwrap();
    let expire_time = DateTime::from_timestamp(1702782276, 0).unwrap();

    let mut sign_ctx = SigningContext {
        bucket: Some("bucket".to_string()),
        key: Some("object.txt".to_string()),
        credentials: Some(credentials),
        region: Some("cn-hangzhou".to_string()),
        product: Some("oss".to_string()),
        auth_method_query: true,
        time: Some(expire_time),
        sign_time: Some(sign_time),
        ..Default::default()
    };

    let signer = SignerV4;
    let result = signer.sign(&mut sign_ctx, &mut req);

    assert!(result.is_ok());

    // Check that signature is in query string
    let keys = query_keys(&req.uri);

    let has_signature = keys.contains(&"x-oss-signature");
    let has_credential = keys.contains(&"x-oss-credential");
    let has_expires = keys.contains(&"x-oss-expires");

    assert!(has_signature);
    assert!(has_credential);
    assert!(has_expires);
}

#[tokio::test]
async fn test_signer_v4_with_additional_headers() {
    let credentials_provider = StaticCredentialsProvider::new("ak", "sk", &[]);
    let credentials = credentials_provider.get_credentials().await.unwrap();

    let mut req = request(
        Method::PUT,
        "https://bucket.oss-cn-hangzhou.aliyuncs.com/test.txt",
    );
    req.insert_header("x-custom-header", "custom-value")
        .unwrap();

    let mut sign_ctx = SigningContext {
        bucket: Some("bucket".to_string()),
        key: Some("test.txt".to_string()),
        credentials: Some(credentials),
        region: Some("cn-hangzhou".to_string()),
        product: Some("oss".to_string()),
        time: Some(DateTime::from_timestamp(1702784856, 0).unwrap()),
        additional_headers: vec!["x-custom-header".to_string()],
        ..Default::default()
    };

    let signer = SignerV4;
    let result = signer.sign(&mut sign_ctx, &mut req);

    assert!(result.is_ok());

    // Authorization should include AdditionalHeaders
    let auth_value = req.header("Authorization").unwrap();
    assert!(auth_value.contains("AdditionalHeaders=x-custom-header"));
}

#[tokio::test]
async fn test_signer_v4_empty_credentials() {
    let credentials = Credentials::default();

    let mut req = request(Method::GET, "https://bucket.oss-cn-hangzhou.aliyuncs.com/");

    let mut sign_ctx = SigningContext {
        bucket: Some("bucket".to_string()),
        credentials: Some(credentials),
        ..Default::default()
    };

    let signer = SignerV4;
    let result = signer.sign(&mut sign_ctx, &mut req);

    assert!(result.is_err());
}

#[tokio::test]
async fn test_signing_context_default() {
    let ctx = SigningContext::default();

    assert!(ctx.bucket.is_none());
    assert!(ctx.key.is_none());
    assert!(ctx.credentials.is_none());
    assert!(ctx.region.is_none());
    assert!(ctx.product.is_none());
    assert!(ctx.time.is_none());
    assert!(ctx.sign_time.is_none());
    assert!(!ctx.auth_method_query);
    assert!(ctx.additional_headers.is_empty());
    assert_eq!(ctx.string_to_sign, "");
}

#[tokio::test]
async fn test_signer_v4_different_regions() {
    let regions = vec![
        "cn-hangzhou",
        "cn-beijing",
        "cn-shanghai",
        "cn-shenzhen",
        "us-west-1",
    ];

    for region in regions {
        let credentials_provider = StaticCredentialsProvider::new("ak", "sk", &[]);
        let credentials = credentials_provider.get_credentials().await.unwrap();

        let mut req = request(
            Method::GET,
            &format!("https://bucket.oss-{}.aliyuncs.com/", region),
        );

        let mut sign_ctx = SigningContext {
            bucket: Some("bucket".to_string()),
            credentials: Some(credentials),
            region: Some(region.to_string()),
            product: Some("oss".to_string()),
            time: Some(DateTime::from_timestamp(1702784856, 0).unwrap()),
            ..Default::default()
        };

        let signer = SignerV4;
        let result = signer.sign(&mut sign_ctx, &mut req);

        assert!(result.is_ok(), "Failed to sign for region: {}", region);
    }
}

#[tokio::test]
async fn test_signer_v4_special_characters_in_key() {
    let credentials_provider = StaticCredentialsProvider::new("ak", "sk", &[]);
    let credentials = credentials_provider.get_credentials().await.unwrap();

    let special_keys = vec![
        "file with spaces.txt",
        "file+with+plus.txt",
        "file/with/slashes.txt",
        "file%with%percent.txt",
    ];

    for key in special_keys {
        let mut req = request(
            Method::GET,
            &format!("https://bucket.oss-cn-hangzhou.aliyuncs.com/{}", key),
        );

        let mut sign_ctx = SigningContext {
            bucket: Some("bucket".to_string()),
            key: Some(key.to_string()),
            credentials: Some(credentials.clone()),
            region: Some("cn-hangzhou".to_string()),
            product: Some("oss".to_string()),
            time: Some(DateTime::from_timestamp(1702784856, 0).unwrap()),
            ..Default::default()
        };

        let signer = SignerV4;
        let result = signer.sign(&mut sign_ctx, &mut req);

        assert!(result.is_ok(), "Failed to sign for key: {}", key);
    }
}
