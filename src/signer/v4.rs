use std::collections::HashSet;
use std::fmt::Write;
use std::time::Duration;

use chrono::Utc;
use hmac::{Hmac, KeyInit, Mac};
use md5::digest::InvalidLength;
use sha2::{Digest, Sha256};

use super::{Signer, SigningContext, now_with_offset};
use crate::ClientError;
use crate::transport::RequestMessage;
use crate::utils::{
    format_http_date, set_url_query, upsert_url_query_pair, url_encode_path, url_query_pairs,
};

/// Encodes `bytes` as a lowercase hexadecimal string.
fn to_hex(bytes: &[u8]) -> String {
    let mut encoded = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        let _ = write!(encoded, "{byte:02x}");
    }
    encoded
}

fn is_default_signed_header(header: &str) -> bool {
    let lowercase_header = header.to_lowercase();
    lowercase_header.starts_with("x-oss-")
        || lowercase_header == "content-type"
        || lowercase_header == "content-md5"
}

fn get_common_additional_headers<'a>(
    headers: &http::HeaderMap,
    additional_headers: &'a [&'a str],
) -> Vec<String> {
    let mut keys = Vec::new();
    for key in additional_headers {
        let lowercase_key = key.to_lowercase();
        if is_default_signed_header(&lowercase_key) {
            // Skip default signed header
            continue;
        } else if headers.contains_key(&lowercase_key) {
            keys.push(lowercase_key);
        }
    }
    keys.sort();
    keys
}

pub struct SignerV4;

impl SignerV4 {
    fn calc_string_to_sign(&self, datetime: &str, scope: &str, canonical_request: &str) -> String {
        let mut hasher = Sha256::new();
        hasher.update(canonical_request.as_bytes());
        let canonical_hash = to_hex(&hasher.finalize());

        format!(
            "{}\n{}\n{}\n{}",
            "OSS4-HMAC-SHA256", datetime, scope, canonical_hash
        )
    }

    fn calc_canonical_request(
        &self,
        ctx: &SigningContext,
        request: &RequestMessage,
        additional_headers: &[&str],
    ) -> String {
        // Canonical URI
        let mut uri = "/".to_string();
        if let Some(bucket) = ctx.bucket.as_ref() {
            uri += format!("{}/", bucket).as_str();
        }
        if let Some(key) = ctx.key.as_ref() {
            uri += key;
        }
        let canonical_uri = url_encode_path(&uri);

        // Canonical Query: the query of the URL is written by url_encode, so its
        // escaped pairs are already in the canonical form; ordering is by key
        // and then by value.
        let mut query = url_query_pairs(&request.uri);
        query.sort_unstable();
        let canonical_query = query
            .iter()
            .map(|(key, value)| {
                if value.is_empty() {
                    (*key).to_string()
                } else {
                    format!("{}={}", key, value)
                }
            })
            .collect::<Vec<String>>()
            .join("&");

        // Canonical Headers
        let mut add_headers_set = HashSet::new();
        for k in additional_headers {
            add_headers_set.insert(k.to_lowercase());
        }
        let mut headers = Vec::<(String, String)>::new();
        for (k, v) in request.headers.iter() {
            let lowercase_k = k.as_str();
            if is_default_signed_header(lowercase_k) || add_headers_set.contains(lowercase_k) {
                if let Ok(value) = v.to_str() {
                    headers.push((lowercase_k.to_string(), value.to_string()));
                }
            }
        }
        headers.sort_by(|a, b| a.0.cmp(&b.0));
        let canonical_headers = headers.iter().fold(String::new(), |mut output, (h, v)| {
            let _ = writeln!(&mut output, "{}:{}", h, v.trim());
            output
        });

        // Additional Headers
        let canonical_additional_headers = additional_headers.join(";");

        // Hashed Payload
        let hash_payload = request
            .header("x-oss-content-sha256")
            .unwrap_or("UNSIGNED-PAYLOAD")
            .to_string();

        format!(
            "{}\n{}\n{}\n{}\n{}\n{}",
            request.method,
            canonical_uri,
            canonical_query,
            canonical_headers,
            canonical_additional_headers,
            hash_payload
        )
    }

    fn build_scope(&self, date: &str, region: &str, product: &str) -> String {
        format!("{}/{}/{}/aliyun_v4_request", date, region, product)
    }

    fn calc_signature(
        &self,
        secret_key: &str,
        date: &str,
        region: &str,
        product: &str,
        string_to_sign: &str,
    ) -> Result<String, InvalidLength> {
        let mut hmac_key =
            Hmac::<Sha256>::new_from_slice(format!("aliyun_v4{}", secret_key).as_bytes())?;
        hmac_key.update(date.as_bytes());
        let h1_key = hmac_key.finalize().into_bytes();

        let mut hmac_key = Hmac::<Sha256>::new_from_slice(&h1_key)?;
        hmac_key.update(region.as_bytes());
        let h2_key = hmac_key.finalize().into_bytes();

        let mut hmac_key = Hmac::<Sha256>::new_from_slice(&h2_key)?;
        hmac_key.update(product.as_bytes());
        let h3_key = hmac_key.finalize().into_bytes();

        let mut hmac_key = Hmac::<Sha256>::new_from_slice(&h3_key)?;
        hmac_key.update("aliyun_v4_request".as_bytes());
        let h4_key = hmac_key.finalize().into_bytes();

        let mut hmac_key = Hmac::<Sha256>::new_from_slice(&h4_key)?;
        hmac_key.update(string_to_sign.as_bytes());
        let h5_key = hmac_key.finalize().into_bytes();

        Ok(to_hex(&h5_key))
    }

    fn auth_header(
        &self,
        ctx: &mut SigningContext,
        request: &mut RequestMessage,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        let cred = ctx
            .credentials
            .as_ref()
            .ok_or_else(|| ClientError::new("InvalidParameter", "Credentials is None"))?;

        // Date
        if ctx.time.is_none() {
            ctx.time = Some(now_with_offset(ctx.clock_offset));
        }
        let utc_datetime = ctx
            .time
            .ok_or_else(|| ClientError::new("InvalidParameter", "Time is None"))?;
        let datetime = utc_datetime.format("%Y%m%dT%H%M%SZ").to_string();
        let date = utc_datetime.format("%Y%m%d").to_string();
        request.insert_header("x-oss-date", datetime.clone())?;
        request.insert_header("Date", format_http_date(&utc_datetime))?;

        // Credentials information
        if !cred.security_token.is_empty() {
            request.insert_header("x-oss-security-token", cred.security_token.clone())?;
        }

        // Other Headers
        request.insert_header("x-oss-content-sha256", "UNSIGNED-PAYLOAD")?;

        // Scope
        let region = ctx.region.as_deref().unwrap_or_default();
        let product = ctx.product.as_deref().unwrap_or_default();
        let scope = self.build_scope(&date, region, product);

        let additional_headers = ctx
            .additional_headers
            .iter()
            .map(|s| s.as_str())
            .collect::<Vec<&str>>();
        let additional_headers =
            get_common_additional_headers(&request.headers, &additional_headers);

        // CanonicalRequest
        let canonical_request = self.calc_canonical_request(
            ctx,
            request,
            &additional_headers
                .iter()
                .map(AsRef::as_ref)
                .collect::<Vec<&str>>(),
        );

        // StringToSign
        let string_to_sign = self.calc_string_to_sign(&datetime, &scope, &canonical_request);
        ctx.string_to_sign.clone_from(&string_to_sign);

        // Signature
        let signature = self.calc_signature(
            &cred.access_key_secret,
            &date,
            region,
            product,
            &string_to_sign,
        )?;

        // Authorization Header
        let additional_headers_str = if additional_headers.is_empty() {
            "".to_string()
        } else {
            format!("AdditionalHeaders={},", additional_headers.join(";"))
        };

        let authorization = format!(
            "{} Credential={}/{},{}Signature={}",
            "OSS4-HMAC-SHA256", cred.access_key_id, scope, additional_headers_str, signature
        );
        request.insert_header("Authorization", authorization)?;

        Ok(())
    }

    fn auth_query(
        &self,
        signing_ctx: &mut SigningContext,
        request: &mut RequestMessage,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        let cred = signing_ctx
            .credentials
            .as_ref()
            .ok_or_else(|| ClientError::new("InvalidParameter", "Credentials is None"))?;

        let datetime_now = signing_ctx.sign_time.unwrap_or_else(Utc::now);
        let datetime = datetime_now.format("%Y%m%dT%H%M%SZ").to_string();
        let date = datetime_now.format("%Y%m%d").to_string();
        let expires = signing_ctx
            .time
            .map_or_else(
                || Duration::from_secs(15 * 60),
                |t| (t - datetime_now).to_std().unwrap_or_default(),
            )
            .as_secs();

        // Scope
        let region = signing_ctx.region.as_deref().unwrap_or_default();
        let product = signing_ctx.product.as_deref().unwrap_or_default();
        let scope = self.build_scope(&date, region, product);

        let additional_headers = signing_ctx
            .additional_headers
            .iter()
            .map(|s| s.as_str())
            .collect::<Vec<&str>>();
        let additional_headers =
            get_common_additional_headers(&request.headers, &additional_headers);

        // Credentials information: the escaped pairs the URL already carries,
        // plus the authorization ones.
        let mut query: Vec<(String, String)> = url_query_pairs(&request.uri)
            .into_iter()
            .map(|(key, value)| (key.to_string(), value.to_string()))
            .collect();
        if !cred.security_token.is_empty() {
            upsert_url_query_pair(&mut query, "x-oss-security-token", &cred.security_token);
        }
        upsert_url_query_pair(&mut query, "x-oss-signature-version", "OSS4-HMAC-SHA256");
        upsert_url_query_pair(&mut query, "x-oss-date", &datetime);
        upsert_url_query_pair(&mut query, "x-oss-expires", &expires.to_string());
        upsert_url_query_pair(
            &mut query,
            "x-oss-credential",
            &format!("{}/{}", cred.access_key_id, scope),
        );
        if !additional_headers.is_empty() {
            upsert_url_query_pair(
                &mut query,
                "x-oss-additional-headers",
                &additional_headers.join(";"),
            );
        }

        set_url_query(
            &mut request.uri,
            query
                .iter()
                .map(|(key, value)| (key.as_str(), value.as_str())),
        );

        // CanonicalRequest
        let canonical_request = self.calc_canonical_request(
            signing_ctx,
            request,
            &additional_headers
                .iter()
                .map(AsRef::as_ref)
                .collect::<Vec<&str>>(),
        );

        // StringToSign
        let string_to_sign = self.calc_string_to_sign(&datetime, &scope, &canonical_request);
        signing_ctx.string_to_sign.clone_from(&string_to_sign);

        // Signature
        let signature = self.calc_signature(
            &cred.access_key_secret,
            &date,
            region,
            product,
            &string_to_sign,
        )?;

        // Authorization Query
        upsert_url_query_pair(&mut query, "x-oss-signature", &signature);

        set_url_query(
            &mut request.uri,
            query
                .iter()
                .map(|(key, value)| (key.as_str(), value.as_str())),
        );

        Ok(())
    }

    pub fn is_signed_header(&self, header: &str) -> bool {
        is_default_signed_header(header)
    }
}

impl Signer for SignerV4 {
    fn sign(
        &self,
        signing_ctx: &mut SigningContext,
        request: &mut RequestMessage,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        if signing_ctx
            .credentials
            .as_ref()
            .and_then(|credentials| credentials.has_keys().then_some(()))
            .is_none()
        {
            return Err(Box::new(ClientError::new(
                "InvalidParameter",
                "SigningContext.Credentials is null or empty.",
            )));
        }

        if signing_ctx.auth_method_query {
            self.auth_query(signing_ctx, request)
        } else {
            self.auth_header(signing_ctx, request)
        }
    }
}

#[cfg(test)]
mod tests {
    use chrono::DateTime;
    use http::Method;
    use url::Url;

    use super::*;
    use crate::credential::{self, Credentials, CredentialsProvider};

    async fn get_cred(id: &str, secret: &str, tokens: &[&str]) -> Credentials {
        let credentials_provider = credential::StaticCredentialsProvider::new(id, secret, tokens);
        credentials_provider.get_credentials().await.unwrap()
    }

    fn build_request() -> RequestMessage {
        let mut request = RequestMessage::new(
            Method::PUT,
            "http://bucket.oss-cn-hangzhou.aliyuncs.com".to_string(),
        );
        request.insert_header("x-oss-head1", "value").unwrap();
        request.insert_header("abc", "value").unwrap();
        request.insert_header("ZAbc", "value").unwrap();
        request.insert_header("XYZ", "value").unwrap();
        request.insert_header("Content-Type", "text/plain").unwrap();
        request
            .insert_header("x-oss-content-sha256", "UNSIGNED-PAYLOAD")
            .unwrap();
        request
    }

    fn add_test_queries(request: &mut RequestMessage) {
        let mut query: Vec<(String, String)> = url_query_pairs(&request.uri)
            .into_iter()
            .map(|(key, value)| (key.to_string(), value.to_string()))
            .collect();
        upsert_url_query_pair(&mut query, "param1", "value1");
        upsert_url_query_pair(&mut query, "+param1", "value3");
        upsert_url_query_pair(&mut query, "|param1", "value4");
        upsert_url_query_pair(&mut query, "+param2", "");
        upsert_url_query_pair(&mut query, "|param2", "");
        upsert_url_query_pair(&mut query, "param2", "");
        set_url_query(
            &mut request.uri,
            query
                .iter()
                .map(|(key, value)| (key.as_str(), value.as_str())),
        );
    }

    #[tokio::test]
    async fn test_v4_auth_header() {
        let cred = get_cred("ak", "sk", &[]).await;
        let mut request = build_request();

        let sign_time = DateTime::from_timestamp(1702743657, 0).unwrap();
        let mut sign_ctx = SigningContext {
            bucket: Some("bucket".into()),
            key: Some("1234+-/123/1.txt".into()),
            credentials: cred.into(),
            product: Some("oss".into()),
            region: Some("cn-hangzhou".into()),
            time: sign_time.into(),
            ..Default::default()
        };

        add_test_queries(&mut request);

        let _ = SignerV4 {}.sign(&mut sign_ctx, &mut request);

        let auth_pat = "OSS4-HMAC-SHA256 \
                        Credential=ak/20231216/cn-hangzhou/oss/aliyun_v4_request,\
                        Signature=e21d18daa82167720f9b1047ae7e7f1ce7cb77a31e8203a7d5f4624fa0284afe";

        assert_eq!(auth_pat, request.header("Authorization").unwrap());
    }

    #[tokio::test]
    async fn test_v4_auth_header_token() {
        let cred = get_cred("ak", "sk", &["token"]).await;
        let mut request = build_request();

        let sign_time = DateTime::from_timestamp(1702784856, 0).unwrap();
        let mut sign_ctx = SigningContext {
            bucket: Some("bucket".into()),
            key: Some("1234+-/123/1.txt".into()),
            credentials: cred.into(),
            product: Some("oss".into()),
            region: Some("cn-hangzhou".into()),
            time: sign_time.into(),
            ..Default::default()
        };

        add_test_queries(&mut request);

        let _ = SignerV4 {}.sign(&mut sign_ctx, &mut request);

        let auth_pat = "OSS4-HMAC-SHA256 \
                        Credential=ak/20231217/cn-hangzhou/oss/aliyun_v4_request,\
                        Signature=b94a3f999cf85bcdc00d332fbd3734ba03e48382c36fa4d5af5df817395bd9ea";

        assert_eq!(auth_pat, request.header("Authorization").unwrap());
    }

    #[tokio::test]
    async fn test_v4_auth_header_with_additional_headers_case_1() {
        let cred = get_cred("ak", "sk", &[]).await;
        let mut request = build_request();

        let sign_time = DateTime::from_timestamp(1702747512, 0).unwrap();
        let mut sign_ctx = SigningContext {
            bucket: Some("bucket".into()),
            key: Some("1234+-/123/1.txt".into()),
            credentials: cred.into(),
            product: Some("oss".into()),
            region: Some("cn-hangzhou".into()),
            time: sign_time.into(),
            additional_headers: vec!["zAbc".into(), "abc".into()],
            ..Default::default()
        };

        add_test_queries(&mut request);

        let _ = SignerV4 {}.sign(&mut sign_ctx, &mut request);

        let auth_pat = "OSS4-HMAC-SHA256 \
                        Credential=ak/20231216/cn-hangzhou/oss/aliyun_v4_request,\
                        AdditionalHeaders=abc;zabc,\
                        Signature=4a4183c187c07c8947db7620deb0a6b38d9fbdd34187b6dbaccb316fa251212f";

        assert_eq!(auth_pat, request.header("Authorization").unwrap());
    }

    #[tokio::test]
    async fn test_v4_auth_header_with_additional_headers_case_2() {
        let cred = get_cred("ak", "sk", &[]).await;
        let mut request = build_request();

        let sign_time = DateTime::from_timestamp(1702747512, 0).unwrap();
        let mut sign_ctx = SigningContext {
            bucket: Some("bucket".into()),
            key: Some("1234+-/123/1.txt".into()),
            credentials: cred.into(),
            product: Some("oss".into()),
            region: Some("cn-hangzhou".into()),
            time: sign_time.into(),
            additional_headers: vec![
                "x-oss-no-exist".into(),
                "zAbc".into(),
                "x-oss-head1".into(),
                "abc".into(),
            ],
            ..Default::default()
        };

        add_test_queries(&mut request);

        let _ = SignerV4 {}.sign(&mut sign_ctx, &mut request);

        let auth_pat = "OSS4-HMAC-SHA256 \
                        Credential=ak/20231216/cn-hangzhou/oss/aliyun_v4_request,\
                        AdditionalHeaders=abc;zabc,\
                        Signature=4a4183c187c07c8947db7620deb0a6b38d9fbdd34187b6dbaccb316fa251212f";

        assert_eq!(auth_pat, request.header("Authorization").unwrap());
    }

    fn build_query_request() -> RequestMessage {
        let mut request = RequestMessage::new(
            Method::PUT,
            "http://bucket.oss-cn-hangzhou.aliyuncs.com".to_string(),
        );
        request.insert_header("x-oss-head1", "value").unwrap();
        request.insert_header("abc", "value").unwrap();
        request.insert_header("ZAbc", "value").unwrap();
        request.insert_header("XYZ", "value").unwrap();
        request
            .insert_header("Content-Type", "application/octet-stream")
            .unwrap();
        request
    }

    #[tokio::test]
    async fn test_v4_auth_query() {
        let cred = get_cred("ak", "sk", &[]).await;
        let mut request = build_query_request();

        let time = DateTime::from_timestamp(1702782276, 0).unwrap();
        let sign_time = DateTime::from_timestamp(1702781677, 0).unwrap();
        let mut sign_ctx = SigningContext {
            bucket: Some("bucket".into()),
            key: Some("1234+-/123/1.txt".into()),
            credentials: cred.into(),
            product: Some("oss".into()),
            region: Some("cn-hangzhou".into()),
            auth_method_query: true,
            time: time.into(),
            sign_time: sign_time.into(),
            ..Default::default()
        };

        add_test_queries(&mut request);

        let _ = SignerV4 {}.sign(&mut sign_ctx, &mut request);

        let sign_url = Url::parse(request.uri.as_str()).unwrap();
        assert_eq!(
            sign_url
                .query_pairs()
                .find(|(k, _)| k == "x-oss-signature-version")
                .unwrap()
                .1,
            "OSS4-HMAC-SHA256"
        );
        assert_eq!(
            sign_url
                .query_pairs()
                .find(|(k, _)| k == "x-oss-expires")
                .unwrap()
                .1,
            "599"
        );
        assert_eq!(
            sign_url
                .query_pairs()
                .find(|(k, _)| k == "x-oss-credential")
                .unwrap()
                .1,
            "ak/20231217/cn-hangzhou/oss/aliyun_v4_request"
        );
        assert_eq!(
            sign_url
                .query_pairs()
                .find(|(k, _)| k == "x-oss-signature")
                .unwrap()
                .1,
            "a39966c61718be0d5b14e668088b3fa07601033f6518ac7b523100014269c0fe"
        );
        assert_eq!(
            sign_url
                .query_pairs()
                .find(|(k, _)| k == "x-oss-additional-headers")
                .unwrap_or_default()
                .1,
            ""
        );
    }

    /// A presigned URL of temporary credentials carries the token as a signed
    /// parameter.
    #[tokio::test]
    async fn test_v4_auth_query_token() {
        let cred = get_cred("ak", "sk", &["token"]).await;
        let mut request = build_query_request();

        let time = DateTime::from_timestamp(1702785987, 0).unwrap();
        let sign_time = DateTime::from_timestamp(1702785388, 0).unwrap();
        let mut sign_ctx = SigningContext {
            bucket: Some("bucket".into()),
            key: Some("1234+-/123/1.txt".into()),
            credentials: cred.into(),
            product: Some("oss".into()),
            region: Some("cn-hangzhou".into()),
            auth_method_query: true,
            time: time.into(),
            sign_time: sign_time.into(),
            ..Default::default()
        };

        add_test_queries(&mut request);

        let _ = SignerV4 {}.sign(&mut sign_ctx, &mut request);

        let sign_url = Url::parse(request.uri.as_str()).unwrap();
        assert_eq!(
            sign_url
                .query_pairs()
                .find(|(k, _)| k == "x-oss-date")
                .unwrap()
                .1,
            "20231217T035628Z"
        );
        assert_eq!(
            sign_url
                .query_pairs()
                .find(|(k, _)| k == "x-oss-expires")
                .unwrap()
                .1,
            "599"
        );
        assert_eq!(
            sign_url
                .query_pairs()
                .find(|(k, _)| k == "x-oss-credential")
                .unwrap()
                .1,
            "ak/20231217/cn-hangzhou/oss/aliyun_v4_request"
        );
        assert_eq!(
            sign_url
                .query_pairs()
                .find(|(k, _)| k == "x-oss-security-token")
                .unwrap()
                .1,
            "token"
        );
        assert_eq!(
            sign_url
                .query_pairs()
                .find(|(k, _)| k == "x-oss-signature")
                .unwrap()
                .1,
            "3817ac9d206cd6dfc90f1c09c00be45005602e55898f26f5ddb06d7892e1f8b5"
        );
        assert!(
            sign_url
                .query_pairs()
                .find(|(k, _)| k == "x-oss-additional-headers")
                .is_none()
        );
    }

    #[tokio::test]
    async fn test_v4_auth_query_with_additional_headers_case_1() {
        let cred = get_cred("ak", "sk", &[]).await;
        let mut request = build_query_request();

        let time = DateTime::from_timestamp(1702784408, 0).unwrap();
        let sign_time = DateTime::from_timestamp(1702783809, 0).unwrap();
        let mut sign_ctx = SigningContext {
            bucket: Some("bucket".into()),
            key: Some("1234+-/123/1.txt".into()),
            credentials: cred.into(),
            product: Some("oss".into()),
            region: Some("cn-hangzhou".into()),
            auth_method_query: true,
            time: time.into(),
            sign_time: sign_time.into(),
            additional_headers: vec!["zAbc".into(), "abc".into()],
            ..Default::default()
        };

        add_test_queries(&mut request);

        let _ = SignerV4 {}.sign(&mut sign_ctx, &mut request);

        let sign_url = Url::parse(request.uri.as_str()).unwrap();
        assert_eq!(
            sign_url
                .query_pairs()
                .find(|(k, _)| k == "x-oss-signature-version")
                .unwrap()
                .1,
            "OSS4-HMAC-SHA256"
        );
        assert_eq!(
            sign_url
                .query_pairs()
                .find(|(k, _)| k == "x-oss-date")
                .unwrap()
                .1,
            "20231217T033009Z"
        );
        assert_eq!(
            sign_url
                .query_pairs()
                .find(|(k, _)| k == "x-oss-expires")
                .unwrap()
                .1,
            "599"
        );
        assert_eq!(
            sign_url
                .query_pairs()
                .find(|(k, _)| k == "x-oss-credential")
                .unwrap()
                .1,
            "ak/20231217/cn-hangzhou/oss/aliyun_v4_request"
        );
        assert_eq!(
            sign_url
                .query_pairs()
                .find(|(k, _)| k == "x-oss-signature")
                .unwrap()
                .1,
            "6bd984bfe531afb6db1f7550983a741b103a8c58e5e14f83ea474c2322dfa2b7"
        );
        assert_eq!(
            sign_url
                .query_pairs()
                .find(|(k, _)| k == "x-oss-additional-headers")
                .unwrap_or_default()
                .1,
            "abc;zabc"
        );
    }

    #[tokio::test]
    async fn test_v4_auth_query_with_additional_headers_case_2() {
        let cred = get_cred("ak", "sk", &[]).await;
        let mut request = build_query_request();

        let time = DateTime::from_timestamp(1702784408, 0).unwrap();
        let sign_time = DateTime::from_timestamp(1702783809, 0).unwrap();
        let mut sign_ctx = SigningContext {
            bucket: Some("bucket".into()),
            key: Some("1234+-/123/1.txt".into()),
            credentials: cred.into(),
            product: Some("oss".into()),
            region: Some("cn-hangzhou".into()),
            auth_method_query: true,
            time: time.into(),
            sign_time: sign_time.into(),
            additional_headers: vec![
                "x-oss-no-exist".into(),
                "abc".into(),
                "x-oss-head1".into(),
                "zAbc".into(),
            ],
            ..Default::default()
        };

        add_test_queries(&mut request);

        let _ = SignerV4 {}.sign(&mut sign_ctx, &mut request);

        let sign_url = Url::parse(request.uri.as_str()).unwrap();
        assert_eq!(
            sign_url
                .query_pairs()
                .find(|(k, _)| k == "x-oss-signature-version")
                .unwrap()
                .1,
            "OSS4-HMAC-SHA256"
        );
        assert_eq!(
            sign_url
                .query_pairs()
                .find(|(k, _)| k == "x-oss-date")
                .unwrap()
                .1,
            "20231217T033009Z"
        );
        assert_eq!(
            sign_url
                .query_pairs()
                .find(|(k, _)| k == "x-oss-expires")
                .unwrap()
                .1,
            "599"
        );
        assert_eq!(
            sign_url
                .query_pairs()
                .find(|(k, _)| k == "x-oss-credential")
                .unwrap()
                .1,
            "ak/20231217/cn-hangzhou/oss/aliyun_v4_request"
        );
        assert_eq!(
            sign_url
                .query_pairs()
                .find(|(k, _)| k == "x-oss-signature")
                .unwrap()
                .1,
            "6bd984bfe531afb6db1f7550983a741b103a8c58e5e14f83ea474c2322dfa2b7"
        );
        assert_eq!(
            sign_url
                .query_pairs()
                .find(|(k, _)| k == "x-oss-additional-headers")
                .unwrap_or_default()
                .1,
            "abc;zabc"
        );
    }
}
