use std::time::Duration;

use base64::{self, Engine};
use chrono::Utc;
use hmac::{Hmac, KeyInit, Mac};
use sha1::Sha1;

use super::{Signer, SigningContext, now_with_offset};
use crate::ClientError;
use crate::transport::RequestMessage;
use crate::utils::{
    format_http_date, set_url_query, upsert_url_query_pair, url_decode, url_query_pairs,
};

/// Query parameters that are part of a V1 signature.
const REQUIRED_SIGNED_PARAMETERS: &[&str] = &[
    "acl",
    "bucketInfo",
    "location",
    "stat",
    "referer",
    "delete",
    "append",
    "tagging",
    "objectMeta",
    "uploads",
    "uploadId",
    "partNumber",
    "security-token",
    "position",
    "response-content-type",
    "response-content-language",
    "response-expires",
    "response-cache-control",
    "response-content-disposition",
    "response-content-encoding",
    "restore",
    "callback",
    "callback-var",
    "versions",
    "versioning",
    "versionId",
    "sequential",
    "continuation-token",
    "regionList",
    "cloudboxes",
    "symlink",
    "seal",
    "cleanRestoredObject",
    "cors",
    "logging",
    "encryption",
    "policy",
    "policyStatus",
    "requestPayment",
    "resourceGroup",
    "transferAcceleration",
    "httpsConfig",
    "bucketArchiveDirectRead",
    "publicAccessBlock",
];

/// This module provides the implementation of the SignerV1 struct, which is
/// responsible for signing requests using the OSS (Object Storage Service) V1
/// authentication method.
///
/// The SignerV1 struct implements the Signer trait, which defines the sign
/// method for signing requests. It also provides methods for generating the
/// authorization header and the authorization query string.
///
/// The signing process involves calculating a string to sign based on the
/// request information and the signing context, and then using HMAC-SHA1 to
/// generate a signature from the string to sign and the access key secret.
///
/// The SignerV1 struct also provides utility methods for checking if a header
/// is a signed header and for determining if a given key is a sub-resource.
pub struct SignerV1;

impl SignerV1 {
    /// Checks if a given key is a sub-resource.
    fn is_sub_resource(list: &[String], key: &str) -> bool {
        list.contains(&key.to_string())
    }

    /// Calculates the string to sign for the request based on the date and the
    /// signing context.
    ///
    /// This method follows the algorithm described in the [Aliyun OSS documentation](https://help.aliyun.com/oss/developer-reference/include-signatures-in-the-authorization-header) for including signatures in the authorization header.
    fn calc_string_to_sign(
        &self,
        date: &str,
        signing_ctx: &SigningContext,
        request: &RequestMessage,
    ) -> String {
        let content_md5 = request.header("Content-MD5").unwrap_or("");
        let content_type = request.header("Content-Type").unwrap_or("");

        let mut headers: Vec<String> = request
            .headers
            .keys()
            .filter_map(|k| {
                let lowercase_key = k.as_str();
                if lowercase_key.starts_with("x-oss-") {
                    Some(lowercase_key.to_string())
                } else {
                    None
                }
            })
            .collect();
        headers.sort();

        let header_items: Vec<String> = headers
            .iter()
            .map(|k| {
                let value = request
                    .headers
                    .get(k)
                    .and_then(|v| v.to_str().ok())
                    .unwrap_or("")
                    .trim();
                format!("{}:{}\n", k, value)
            })
            .collect();

        let canonicalized_oss_headers = header_items.join("");

        // The canonicalized resource carries the unescaped values, so the
        // escaped pairs of the URL are decoded before being selected.
        let query_pairs: Vec<(String, String)> = url_query_pairs(&request.uri)
            .into_iter()
            .map(|(key, value)| (url_decode(key).into_owned(), url_decode(value).into_owned()))
            .filter(|(key, _)| {
                REQUIRED_SIGNED_PARAMETERS.contains(&key.as_str())
                    || key.starts_with("x-oss-")
                    || Self::is_sub_resource(&signing_ctx.sub_resource, key)
            })
            .collect();

        let mut params: Vec<String> = query_pairs.iter().map(|(k, _)| k.clone()).collect();
        params.sort();

        let param_items: Vec<String> = params
            .iter()
            .map(|k| {
                let v = query_pairs
                    .iter()
                    .find(|(key, _)| key == k)
                    .map(|(_, value)| value.clone())
                    .unwrap_or_default();
                if !v.is_empty() {
                    format!("{}={}", k, v)
                } else {
                    k.to_string()
                }
            })
            .collect();
        let sub_resource = param_items.join("&");

        let mut canonicalized_resource = "/".to_string();
        if let Some(bucket) = &signing_ctx.bucket {
            canonicalized_resource += format!("{}/", bucket).as_str();
        }
        if let Some(key) = &signing_ctx.key {
            canonicalized_resource += key;
        }
        if !sub_resource.is_empty() {
            canonicalized_resource += format!("?{}", sub_resource).as_str();
        }

        format!(
            "{}\n{}\n{}\n{}\n{}{}", // No LF between oss headers and resource
            request.method,
            content_md5,
            content_type,
            date,
            canonicalized_oss_headers,
            canonicalized_resource
        )
    }

    /// Generates the authorization header for the request based on the signing
    /// context.
    ///
    /// This method calculates the string to sign, generates the signature using
    /// HMAC-SHA1, and adds the authorization header to the request.
    fn auth_header(
        &self,
        ctx: &mut SigningContext,
        request: &mut RequestMessage,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        let cred = ctx
            .credentials
            .as_ref()
            .ok_or_else(|| ClientError::new("InvalidParameter", "Credentials is None"))?;

        if ctx.time.is_none() {
            ctx.time = Some(now_with_offset(ctx.clock_offset));
        }
        let datetime = ctx
            .time
            .ok_or_else(|| ClientError::new("InvalidParameter", "Time is None"))?;
        // The service only accepts the GMT form of an RFC 1123 date, and the
        // value is signed as it is sent.
        let datetime_string = format_http_date(&datetime);

        if !cred.security_token.is_empty() {
            request.insert_header("x-oss-security-token", cred.security_token.clone())?;
        }

        let string_to_sign = self.calc_string_to_sign(datetime_string.as_str(), ctx, request);
        ctx.string_to_sign.clone_from(&string_to_sign);

        let mut hmac = Hmac::<Sha1>::new_from_slice(cred.access_key_secret.as_bytes())?;
        hmac.update(string_to_sign.as_bytes());
        let signature =
            base64::engine::general_purpose::STANDARD.encode(hmac.finalize().into_bytes());

        request.insert_header("Date", datetime_string)?;

        request.insert_header(
            "Authorization",
            format!("OSS {}:{}", cred.access_key_id, signature),
        )?;

        Ok(())
    }

    /// Generates the authorization query string for the request based on the
    /// signing context.
    ///
    /// This method calculates the string to sign, generates the signature using
    /// HMAC-SHA1, and adds the authorization query parameters to the request
    /// URL.
    fn auth_query(
        &self,
        ctx: &mut SigningContext,
        request: &mut RequestMessage,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        let cred = ctx
            .credentials
            .as_ref()
            .ok_or_else(|| ClientError::new("InvalidParameter", "Credentials is None"))?;

        if ctx.time.is_none() {
            ctx.time = Some(Utc::now() + Duration::from_secs(15 * 60));
        }
        let datetime = format!(
            "{}",
            ctx.time
                .ok_or_else(|| ClientError::new("InvalidParameter", "Time is None"))?
                .timestamp()
        );

        // The escaped pairs the URL already carries, plus the security token;
        // the token has to be in the URL before the signature is calculated.
        let mut query: Vec<(String, String)> = url_query_pairs(&request.uri)
            .into_iter()
            .map(|(key, value)| (key.to_string(), value.to_string()))
            .collect();
        if !cred.security_token.is_empty() {
            upsert_url_query_pair(&mut query, "security-token", &cred.security_token);
            set_url_query(
                &mut request.uri,
                query
                    .iter()
                    .map(|(key, value)| (key.as_str(), value.as_str())),
            );
        }

        let string_to_sign = self.calc_string_to_sign(&datetime, ctx, request);
        ctx.string_to_sign.clone_from(&string_to_sign);

        let mut hmac = Hmac::<Sha1>::new_from_slice(cred.access_key_secret.as_bytes())?;
        hmac.update(string_to_sign.as_bytes());
        let signature =
            base64::engine::general_purpose::STANDARD.encode(hmac.finalize().into_bytes());

        upsert_url_query_pair(&mut query, "Expires", &datetime);
        upsert_url_query_pair(&mut query, "OSSAccessKeyId", &cred.access_key_id);
        upsert_url_query_pair(&mut query, "Signature", &signature);

        set_url_query(
            &mut request.uri,
            query
                .iter()
                .map(|(key, value)| (key.as_str(), value.as_str())),
        );

        Ok(())
    }

    /// Checks if a given header is a signed header.
    ///
    /// This method checks if the header starts with "x-oss-" or if
    /// it is one of the predefined headers.
    pub fn is_signed_header(&self, header: &str) -> bool {
        let lowercase_header = header.to_lowercase();
        lowercase_header.starts_with("x-oss-")
            || lowercase_header == "date"
            || lowercase_header == "content-type"
            || lowercase_header == "content-md5"
    }
}

impl Signer for SignerV1 {
    /// Signs the request using the OSS V1 authentication method.
    ///
    /// This method first checks if the signing context has valid credentials.
    /// It then calls either the auth_header or auth_query method based on the
    /// auth_method_query flag in the signing context.
    fn sign(
        &self,
        ctx: &mut SigningContext,
        request: &mut RequestMessage,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        if let Some(credentials) = ctx.credentials.as_ref() {
            if !credentials.has_keys() {
                return Err(Box::new(ClientError::new(
                    "InvalidParameter",
                    "SigningContext.Credentials is empty.",
                )));
            }
        } else {
            return Err(Box::new(ClientError::new(
                "InvalidParameter",
                "SigningContext.Credentials is None.",
            )));
        }

        if ctx.auth_method_query {
            self.auth_query(ctx, request)
        } else {
            self.auth_header(ctx, request)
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

    #[test]
    fn test_is_sub_resource() {
        let list = vec![
            "acl".to_string(),
            "location".to_string(),
            "tagging".to_string(),
        ];
        assert!(SignerV1::is_sub_resource(&list, "acl"));
        assert!(!SignerV1::is_sub_resource(&list, "bucketInfo"));
        assert!(SignerV1::is_sub_resource(&list, "tagging"));
    }

    async fn get_cred(id: &str, secret: &str, tokens: &[&str]) -> Credentials {
        let credentials_provider = credential::StaticCredentialsProvider::new(id, secret, tokens);
        credentials_provider.get_credentials().await.unwrap()
    }

    #[tokio::test]
    async fn test_auth_header_case_1() {
        let cred = get_cred("ak", "sk", &[]).await;

        let mut request = RequestMessage::new(
            Method::PUT,
            "http://examplebucket.oss-cn-hangzhou.aliyuncs.com".to_string(),
        );
        request
            .insert_header("Content-MD5", "eB5eJF1ptWaXm4bijSPyxw==")
            .unwrap();
        request.insert_header("Content-Type", "text/html").unwrap();
        request.insert_header("x-oss-meta-author", "alice").unwrap();
        request
            .insert_header("x-oss-meta-magic", "abracadabra")
            .unwrap();
        request
            .insert_header("x-oss-date", "Wed, 28 Dec 2022 10:27:41 GMT")
            .unwrap();

        let sign_datetime = DateTime::parse_from_rfc2822("Wed, 28 Dec 2022 10:27:41 GMT").unwrap();
        let sign_time: DateTime<Utc> = sign_datetime.into();
        let mut sign_ctx = SigningContext {
            bucket: Some("examplebucket".into()),
            key: Some("nelson".into()),
            credentials: cred.into(),
            time: sign_time.into(),
            ..Default::default()
        };

        let signer = SignerV1 {};
        let _ = signer.sign(&mut sign_ctx, &mut request);

        let sign_to_string = "PUT\neB5eJF1ptWaXm4bijSPyxw==\ntext/html\nWed, 28 Dec 2022 10:27:41 \
                              GMT\nx-oss-date:Wed, 28 Dec 2022 10:27:41 \
                              GMT\nx-oss-meta-author:alice\nx-oss-meta-magic:abracadabra\n/\
                              examplebucket/nelson";
        assert_eq!(sign_to_string, sign_ctx.string_to_sign);
        assert_eq!(sign_time, sign_ctx.time.unwrap());

        assert_eq!(
            "OSS ak:kSHKmLxlyEAKtZPkJhG9bZb5k7M=",
            request.header("Authorization").unwrap()
        );
        assert_eq!(
            "Wed, 28 Dec 2022 10:27:41 GMT",
            request.header("Date").unwrap()
        );
        assert!(request.header("x-oss-security-token").is_none());
    }

    #[tokio::test]
    async fn test_auth_header_case_2() {
        let cred = get_cred("ak", "sk", &[]).await;

        let mut request = RequestMessage::new(
            Method::PUT,
            "http://examplebucket.oss-cn-hangzhou.aliyuncs.com/?acl".to_string(),
        );
        request
            .insert_header("Content-MD5", "eB5eJF1ptWaXm4bijSPyxw==")
            .unwrap();
        request.insert_header("Content-Type", "text/html").unwrap();
        request.insert_header("x-oss-meta-author", "alice").unwrap();
        request
            .insert_header("x-oss-meta-magic", "abracadabra")
            .unwrap();
        request
            .insert_header("x-oss-date", "Wed, 28 Dec 2022 10:27:41 GMT")
            .unwrap();

        let sign_datetime = DateTime::parse_from_rfc2822("Wed, 28 Dec 2022 10:27:41 GMT").unwrap();
        let sign_time: DateTime<Utc> = sign_datetime.into();
        let mut sign_ctx = SigningContext {
            bucket: Some("examplebucket".into()),
            key: Some("nelson".into()),
            credentials: cred.into(),
            time: sign_time.into(),
            ..Default::default()
        };

        let _ = SignerV1 {}.sign(&mut sign_ctx, &mut request);

        let sign_to_string = "PUT\neB5eJF1ptWaXm4bijSPyxw==\ntext/html\nWed, 28 Dec 2022 10:27:41 \
                              GMT\nx-oss-date:Wed, 28 Dec 2022 10:27:41 \
                              GMT\nx-oss-meta-author:alice\nx-oss-meta-magic:abracadabra\n/\
                              examplebucket/nelson?acl";
        assert_eq!(sign_to_string, sign_ctx.string_to_sign);
        assert_eq!(sign_time, sign_ctx.time.unwrap());
        assert_eq!(
            "OSS ak:/afkugFbmWDQ967j1vr6zygBLQk=",
            request.header("Authorization").unwrap()
        );
    }

    #[tokio::test]
    async fn test_auth_header_case_3() {
        let cred = get_cred("ak", "sk", &[]).await;

        let mut request = RequestMessage::new(
            Method::GET,
            "http://examplebucket.oss-cn-hangzhou.aliyuncs.com/?resourceGroup&non-resousce=null"
                .to_string(),
        );
        request
            .insert_header("x-oss-date", "Wed, 28 Dec 2022 10:27:41 GMT")
            .unwrap();

        let sign_datetime = DateTime::parse_from_rfc2822("Wed, 28 Dec 2022 10:27:41 GMT").unwrap();
        let sign_time: DateTime<Utc> = sign_datetime.into();
        let sign_ctx = &mut SigningContext {
            bucket: Some("examplebucket".into()),
            credentials: cred.into(),
            time: sign_time.into(),
            sub_resource: vec!["resourceGroup".to_string()],
            ..Default::default()
        };

        let _ = SignerV1 {}.sign(sign_ctx, &mut request);

        let sign_to_string = "GET\n\n\nWed, 28 Dec 2022 10:27:41 GMT\nx-oss-date:Wed, 28 Dec 2022 \
                              10:27:41 GMT\n/examplebucket/?resourceGroup";
        assert_eq!(sign_to_string, sign_ctx.string_to_sign);
        assert_eq!(sign_time, sign_ctx.time.unwrap());
        assert_eq!(
            "OSS ak:vkQmfuUDyi1uDi3bKt67oemssIs=",
            request.header("Authorization").unwrap()
        );
    }

    /// Credentials that carry a security token add the token header before the
    /// string to sign is calculated, and the token line joins the canonicalized
    /// headers.
    #[tokio::test]
    async fn test_auth_header_token() {
        let cred = get_cred("ak", "sk", &["token"]).await;

        let mut request = RequestMessage::new(
            Method::PUT,
            "http://examplebucket.oss-cn-hangzhou.aliyuncs.com".to_string(),
        );
        request
            .insert_header("Content-MD5", "eB5eJF1ptWaXm4bijSPyxw==")
            .unwrap();
        request.insert_header("Content-Type", "text/html").unwrap();
        request.insert_header("x-oss-meta-author", "alice").unwrap();
        request
            .insert_header("x-oss-meta-magic", "abracadabra")
            .unwrap();
        request
            .insert_header("x-oss-date", "Wed, 28 Dec 2022 10:27:41 GMT")
            .unwrap();

        let sign_time: DateTime<Utc> =
            DateTime::parse_from_rfc2822("Wed, 28 Dec 2022 10:27:41 GMT")
                .unwrap()
                .into();
        let mut sign_ctx = SigningContext {
            bucket: Some("examplebucket".into()),
            key: Some("nelson".into()),
            credentials: cred.into(),
            time: sign_time.into(),
            ..Default::default()
        };

        let _ = SignerV1 {}.sign(&mut sign_ctx, &mut request);

        let sign_to_string = "PUT\neB5eJF1ptWaXm4bijSPyxw==\ntext/html\nWed, 28 Dec 2022 10:27:41 \
                              GMT\nx-oss-date:Wed, 28 Dec 2022 10:27:41 \
                              GMT\nx-oss-meta-author:alice\nx-oss-meta-magic:abracadabra\n\
                              x-oss-security-token:token\n/examplebucket/nelson";
        assert_eq!(sign_to_string, sign_ctx.string_to_sign);
        assert_eq!(
            "OSS ak:H3PAlN3Vucn74tPVEqaQC4AnLwQ=",
            request.header("Authorization").unwrap()
        );
        assert_eq!("token", request.header("x-oss-security-token").unwrap());
    }

    /// A retry signs a request that already carries a token header: the header of
    /// the refreshed credentials replaces the old one, in the request and in the
    /// string to sign.
    #[tokio::test]
    async fn test_auth_header_resign_with_refreshed_token() {
        let sign_time: DateTime<Utc> =
            DateTime::parse_from_rfc2822("Wed, 28 Dec 2022 10:27:41 GMT")
                .unwrap()
                .into();

        let mut request = RequestMessage::new(
            Method::PUT,
            "http://examplebucket.oss-cn-hangzhou.aliyuncs.com".to_string(),
        );
        request
            .insert_header("Content-MD5", "eB5eJF1ptWaXm4bijSPyxw==")
            .unwrap();
        request.insert_header("Content-Type", "text/html").unwrap();
        request.insert_header("x-oss-meta-author", "alice").unwrap();
        request
            .insert_header("x-oss-meta-magic", "abracadabra")
            .unwrap();
        request
            .insert_header("x-oss-date", "Wed, 28 Dec 2022 10:27:41 GMT")
            .unwrap();

        let mut sign_ctx = SigningContext {
            bucket: Some("examplebucket".into()),
            key: Some("nelson".into()),
            credentials: get_cred("ak", "sk", &["token1"]).await.into(),
            time: sign_time.into(),
            ..Default::default()
        };

        let _ = SignerV1 {}.sign(&mut sign_ctx, &mut request);
        assert_eq!(
            "OSS ak:CU9v3IB2VRXcMrShMhv+ABW1UPM=",
            request.header("Authorization").unwrap()
        );

        sign_ctx.credentials = Some(get_cred("ak", "sk", &["token2"]).await);
        let _ = SignerV1 {}.sign(&mut sign_ctx, &mut request);

        assert!(
            sign_ctx
                .string_to_sign
                .contains("x-oss-security-token:token2\n"),
            "string to sign: {}",
            sign_ctx.string_to_sign
        );
        assert!(
            !sign_ctx.string_to_sign.contains("token1"),
            "string to sign: {}",
            sign_ctx.string_to_sign
        );
        assert_eq!(
            "OSS ak:5vpFoOU/36/tbxZuUmxP5rCV+bU=",
            request.header("Authorization").unwrap()
        );
        assert_eq!(
            1,
            request
                .headers
                .get_all("x-oss-security-token")
                .iter()
                .count(),
            "the request keeps a single token header"
        );
        assert_eq!("token2", request.header("x-oss-security-token").unwrap());
    }

    /// The canonicalized headers are named in lower case, ordered by name and
    /// carry trimmed values.
    #[tokio::test]
    async fn test_auth_header_canonicalized_headers() {
        let cred = get_cred("ak", "sk", &["token"]).await;

        let mut request = RequestMessage::new(
            Method::PUT,
            "http://examplebucket.oss-cn-hangzhou.aliyuncs.com/nelson?acl".to_string(),
        );
        request.insert_header("Content-Type", "text/plain").unwrap();
        request
            .insert_header("X-OSS-META-Author", "  alice  ")
            .unwrap();
        request
            .insert_header("x-oss-meta-magic", "abracadabra")
            .unwrap();

        let sign_time: DateTime<Utc> =
            DateTime::parse_from_rfc2822("Wed, 28 Dec 2022 10:27:41 GMT")
                .unwrap()
                .into();
        let mut sign_ctx = SigningContext {
            bucket: Some("examplebucket".into()),
            key: Some("nelson".into()),
            credentials: cred.into(),
            time: sign_time.into(),
            ..Default::default()
        };

        let _ = SignerV1 {}.sign(&mut sign_ctx, &mut request);

        let sign_to_string = "PUT\n\ntext/plain\nWed, 28 Dec 2022 10:27:41 \
                              GMT\nx-oss-meta-author:alice\nx-oss-meta-magic:abracadabra\n\
                              x-oss-security-token:token\n/examplebucket/nelson?acl";
        assert_eq!(sign_to_string, sign_ctx.string_to_sign);
        assert_eq!(
            "OSS ak:yavRrSl0JLY2bu/JOfISFh8DPws=",
            request.header("Authorization").unwrap()
        );
    }

    /// Appending writes at a position and sealing seals at one, so both queries
    /// belong to the canonicalized resource. Only the parameters of the list are
    /// carried over, and they are sorted by name.
    #[tokio::test]
    async fn test_auth_header_append_and_seal() {
        let cred = get_cred("ak", "sk", &[]).await;
        let sign_time: DateTime<Utc> =
            DateTime::parse_from_rfc2822("Wed, 28 Dec 2022 10:27:41 GMT")
                .unwrap()
                .into();

        let mut request = RequestMessage::new(
            Method::POST,
            "http://examplebucket.oss-cn-hangzhou.aliyuncs.com/object?append&position=11"
                .to_string(),
        );
        request
            .insert_header("x-oss-date", "Wed, 28 Dec 2022 10:27:41 GMT")
            .unwrap();
        let sign_ctx = &mut SigningContext {
            bucket: Some("examplebucket".into()),
            key: Some("object".into()),
            credentials: cred.clone().into(),
            time: sign_time.into(),
            ..Default::default()
        };
        let _ = SignerV1 {}.sign(sign_ctx, &mut request);
        assert_eq!(
            "POST\n\n\nWed, 28 Dec 2022 10:27:41 GMT\nx-oss-date:Wed, 28 Dec 2022 \
             10:27:41 GMT\n/examplebucket/object?append&position=11",
            sign_ctx.string_to_sign
        );

        let mut request = RequestMessage::new(
            Method::POST,
            "http://examplebucket.oss-cn-hangzhou.aliyuncs.com/object?seal&position=11".to_string(),
        );
        request
            .insert_header("x-oss-date", "Wed, 28 Dec 2022 10:27:41 GMT")
            .unwrap();
        let sign_ctx = &mut SigningContext {
            bucket: Some("examplebucket".into()),
            key: Some("object".into()),
            credentials: cred.into(),
            time: sign_time.into(),
            ..Default::default()
        };
        let _ = SignerV1 {}.sign(sign_ctx, &mut request);
        assert_eq!(
            "POST\n\n\nWed, 28 Dec 2022 10:27:41 GMT\nx-oss-date:Wed, 28 Dec 2022 \
             10:27:41 GMT\n/examplebucket/object?position=11&seal",
            sign_ctx.string_to_sign
        );
    }

    /// Restoring carries a task body and cleaning a restored object states
    /// nothing, so both are identified by their own query parameter alone, which
    /// has to reach the canonicalized resource.
    #[tokio::test]
    async fn test_auth_header_restore_and_clean_restored() {
        let cred = get_cred("ak", "sk", &[]).await;
        let sign_time: DateTime<Utc> =
            DateTime::parse_from_rfc2822("Wed, 28 Dec 2022 10:27:41 GMT")
                .unwrap()
                .into();

        let mut request = RequestMessage::new(
            Method::POST,
            "http://examplebucket.oss-cn-hangzhou.aliyuncs.com/object?restore&versionId=v1"
                .to_string(),
        );
        request
            .insert_header("x-oss-date", "Wed, 28 Dec 2022 10:27:41 GMT")
            .unwrap();
        let sign_ctx = &mut SigningContext {
            bucket: Some("examplebucket".into()),
            key: Some("object".into()),
            credentials: cred.clone().into(),
            time: sign_time.into(),
            ..Default::default()
        };
        let _ = SignerV1 {}.sign(sign_ctx, &mut request);
        assert_eq!(
            "POST\n\n\nWed, 28 Dec 2022 10:27:41 GMT\nx-oss-date:Wed, 28 Dec 2022 \
             10:27:41 GMT\n/examplebucket/object?restore&versionId=v1",
            sign_ctx.string_to_sign
        );

        let mut request = RequestMessage::new(
            Method::POST,
            "http://examplebucket.oss-cn-hangzhou.aliyuncs.com/object?cleanRestoredObject"
                .to_string(),
        );
        request
            .insert_header("x-oss-date", "Wed, 28 Dec 2022 10:27:41 GMT")
            .unwrap();
        let sign_ctx = &mut SigningContext {
            bucket: Some("examplebucket".into()),
            key: Some("object".into()),
            credentials: cred.into(),
            time: sign_time.into(),
            ..Default::default()
        };
        let _ = SignerV1 {}.sign(sign_ctx, &mut request);
        assert_eq!(
            "POST\n\n\nWed, 28 Dec 2022 10:27:41 GMT\nx-oss-date:Wed, 28 Dec 2022 \
             10:27:41 GMT\n/examplebucket/object?cleanRestoredObject",
            sign_ctx.string_to_sign
        );
    }

    /// Hotlink protection is configured through the `referer` subresource of a
    /// bucket, which has to reach the canonicalized resource on both calls.
    #[tokio::test]
    async fn test_auth_header_bucket_referer() {
        let cred = get_cred("ak", "sk", &[]).await;
        let sign_time: DateTime<Utc> =
            DateTime::parse_from_rfc2822("Wed, 28 Dec 2022 10:27:41 GMT")
                .unwrap()
                .into();

        let mut request = RequestMessage::new(
            Method::PUT,
            "http://examplebucket.oss-cn-hangzhou.aliyuncs.com/?referer".to_string(),
        );
        request
            .insert_header("x-oss-date", "Wed, 28 Dec 2022 10:27:41 GMT")
            .unwrap();
        request
            .insert_header("Content-MD5", "1B2M2Y8AsgTpgAmY7PhCfg==")
            .unwrap();
        request
            .insert_header("Content-Type", "application/xml")
            .unwrap();
        let sign_ctx = &mut SigningContext {
            bucket: Some("examplebucket".into()),
            credentials: cred.clone().into(),
            time: sign_time.into(),
            ..Default::default()
        };
        let _ = SignerV1 {}.sign(sign_ctx, &mut request);
        assert_eq!(
            "PUT\n1B2M2Y8AsgTpgAmY7PhCfg==\napplication/xml\nWed, 28 Dec 2022 10:27:41 GMT\n\
             x-oss-date:Wed, 28 Dec 2022 10:27:41 GMT\n/examplebucket/?referer",
            sign_ctx.string_to_sign
        );

        let mut request = RequestMessage::new(
            Method::GET,
            "http://examplebucket.oss-cn-hangzhou.aliyuncs.com/?referer".to_string(),
        );
        request
            .insert_header("x-oss-date", "Wed, 28 Dec 2022 10:27:41 GMT")
            .unwrap();
        request
            .insert_header("Content-MD5", "1B2M2Y8AsgTpgAmY7PhCfg==")
            .unwrap();
        request
            .insert_header("Content-Type", "application/xml")
            .unwrap();
        let sign_ctx = &mut SigningContext {
            bucket: Some("examplebucket".into()),
            credentials: cred.into(),
            time: sign_time.into(),
            ..Default::default()
        };
        let _ = SignerV1 {}.sign(sign_ctx, &mut request);
        assert_eq!(
            "GET\n1B2M2Y8AsgTpgAmY7PhCfg==\napplication/xml\nWed, 28 Dec 2022 10:27:41 GMT\n\
             x-oss-date:Wed, 28 Dec 2022 10:27:41 GMT\n/examplebucket/?referer",
            sign_ctx.string_to_sign
        );
    }

    /// The CORS rules are managed through the `cors` subresource of a bucket, so
    /// all three of its operations carry it into the canonicalized resource.
    #[tokio::test]
    async fn test_auth_header_bucket_cors() {
        let cred = get_cred("ak", "sk", &[]).await;
        let sign_time: DateTime<Utc> =
            DateTime::parse_from_rfc2822("Wed, 28 Dec 2022 10:27:41 GMT")
                .unwrap()
                .into();

        for method in [Method::PUT, Method::GET, Method::DELETE] {
            let mut request = RequestMessage::new(
                method.clone(),
                "http://examplebucket.oss-cn-hangzhou.aliyuncs.com/?cors".to_string(),
            );
            request
                .insert_header("x-oss-date", "Wed, 28 Dec 2022 10:27:41 GMT")
                .unwrap();
            request
                .insert_header("Content-MD5", "1B2M2Y8AsgTpgAmY7PhCfg==")
                .unwrap();
            request
                .insert_header("Content-Type", "application/xml")
                .unwrap();
            let sign_ctx = &mut SigningContext {
                bucket: Some("examplebucket".into()),
                credentials: cred.clone().into(),
                time: sign_time.into(),
                ..Default::default()
            };
            let _ = SignerV1 {}.sign(sign_ctx, &mut request);
            assert_eq!(
                format!(
                    "{method}\n1B2M2Y8AsgTpgAmY7PhCfg==\napplication/xml\n\
                     Wed, 28 Dec 2022 10:27:41 GMT\nx-oss-date:Wed, 28 Dec 2022 10:27:41 GMT\n\
                     /examplebucket/?cors"
                ),
                sign_ctx.string_to_sign
            );
        }
    }

    /// Access log collection is managed through the `logging` subresource of a
    /// bucket, so all three of its operations carry it into the canonicalized
    /// resource.
    #[tokio::test]
    async fn test_auth_header_bucket_logging() {
        let cred = get_cred("ak", "sk", &[]).await;
        let sign_time: DateTime<Utc> =
            DateTime::parse_from_rfc2822("Wed, 28 Dec 2022 10:27:41 GMT")
                .unwrap()
                .into();

        for method in [Method::PUT, Method::GET, Method::DELETE] {
            let mut request = RequestMessage::new(
                method.clone(),
                "http://examplebucket.oss-cn-hangzhou.aliyuncs.com/?logging".to_string(),
            );
            request
                .insert_header("x-oss-date", "Wed, 28 Dec 2022 10:27:41 GMT")
                .unwrap();
            request
                .insert_header("Content-MD5", "1B2M2Y8AsgTpgAmY7PhCfg==")
                .unwrap();
            request
                .insert_header("Content-Type", "application/xml")
                .unwrap();
            let sign_ctx = &mut SigningContext {
                bucket: Some("examplebucket".into()),
                credentials: cred.clone().into(),
                time: sign_time.into(),
                ..Default::default()
            };
            let _ = SignerV1 {}.sign(sign_ctx, &mut request);
            assert_eq!(
                format!(
                    "{method}\n1B2M2Y8AsgTpgAmY7PhCfg==\napplication/xml\n\
                     Wed, 28 Dec 2022 10:27:41 GMT\nx-oss-date:Wed, 28 Dec 2022 10:27:41 GMT\n\
                     /examplebucket/?logging"
                ),
                sign_ctx.string_to_sign
            );
        }
    }

    /// The default encryption method is managed through the `encryption` subresource
    /// of a bucket, so all three of its operations carry it into the canonicalized
    /// resource.
    #[tokio::test]
    async fn test_auth_header_bucket_encryption() {
        let cred = get_cred("ak", "sk", &[]).await;
        let sign_time: DateTime<Utc> =
            DateTime::parse_from_rfc2822("Wed, 28 Dec 2022 10:27:41 GMT")
                .unwrap()
                .into();

        for method in [Method::PUT, Method::GET, Method::DELETE] {
            let mut request = RequestMessage::new(
                method.clone(),
                "http://examplebucket.oss-cn-hangzhou.aliyuncs.com/?encryption".to_string(),
            );
            request
                .insert_header("x-oss-date", "Wed, 28 Dec 2022 10:27:41 GMT")
                .unwrap();
            request
                .insert_header("Content-MD5", "1B2M2Y8AsgTpgAmY7PhCfg==")
                .unwrap();
            request
                .insert_header("Content-Type", "application/xml")
                .unwrap();
            let sign_ctx = &mut SigningContext {
                bucket: Some("examplebucket".into()),
                credentials: cred.clone().into(),
                time: sign_time.into(),
                ..Default::default()
            };
            let _ = SignerV1 {}.sign(sign_ctx, &mut request);
            assert_eq!(
                format!(
                    "{method}\n1B2M2Y8AsgTpgAmY7PhCfg==\napplication/xml\n\
                     Wed, 28 Dec 2022 10:27:41 GMT\nx-oss-date:Wed, 28 Dec 2022 10:27:41 GMT\n\
                     /examplebucket/?encryption"
                ),
                sign_ctx.string_to_sign
            );
        }
    }

    /// A bucket policy is managed through the `policy` subresource and its
    /// public-access verdict through `policyStatus`, so each of the four operations
    /// carries its own subresource into the canonicalized resource. The write is the
    /// only one whose body is a JSON document.
    #[tokio::test]
    async fn test_auth_header_bucket_policy() {
        let cred = get_cred("ak", "sk", &[]).await;
        let sign_time: DateTime<Utc> =
            DateTime::parse_from_rfc2822("Wed, 28 Dec 2022 10:27:41 GMT")
                .unwrap()
                .into();

        for (method, subresource, content_type) in [
            (Method::PUT, "policy", "application/json"),
            (Method::GET, "policy", "application/xml"),
            (Method::DELETE, "policy", "application/xml"),
            (Method::GET, "policyStatus", "application/xml"),
        ] {
            let mut request = RequestMessage::new(
                method.clone(),
                format!("http://examplebucket.oss-cn-hangzhou.aliyuncs.com/?{subresource}"),
            );
            request
                .insert_header("x-oss-date", "Wed, 28 Dec 2022 10:27:41 GMT")
                .unwrap();
            request
                .insert_header("Content-MD5", "1B2M2Y8AsgTpgAmY7PhCfg==")
                .unwrap();
            request.insert_header("Content-Type", content_type).unwrap();
            let sign_ctx = &mut SigningContext {
                bucket: Some("examplebucket".into()),
                credentials: cred.clone().into(),
                time: sign_time.into(),
                ..Default::default()
            };
            let _ = SignerV1 {}.sign(sign_ctx, &mut request);
            assert_eq!(
                format!(
                    "{method}\n1B2M2Y8AsgTpgAmY7PhCfg==\n{content_type}\n\
                     Wed, 28 Dec 2022 10:27:41 GMT\nx-oss-date:Wed, 28 Dec 2022 10:27:41 GMT\n\
                     /examplebucket/?{subresource}"
                ),
                sign_ctx.string_to_sign
            );
        }
    }

    /// The pay-by-requester setting is managed through the `requestPayment` subresource
    /// of a bucket, so both of its operations carry it into the canonicalized resource.
    #[tokio::test]
    async fn test_auth_header_bucket_request_payment() {
        let cred = get_cred("ak", "sk", &[]).await;
        let sign_time: DateTime<Utc> =
            DateTime::parse_from_rfc2822("Wed, 28 Dec 2022 10:27:41 GMT")
                .unwrap()
                .into();

        for method in [Method::PUT, Method::GET] {
            let mut request = RequestMessage::new(
                method.clone(),
                "http://examplebucket.oss-cn-hangzhou.aliyuncs.com/?requestPayment".to_string(),
            );
            request
                .insert_header("x-oss-date", "Wed, 28 Dec 2022 10:27:41 GMT")
                .unwrap();
            request
                .insert_header("Content-MD5", "1B2M2Y8AsgTpgAmY7PhCfg==")
                .unwrap();
            request
                .insert_header("Content-Type", "application/xml")
                .unwrap();
            let sign_ctx = &mut SigningContext {
                bucket: Some("examplebucket".into()),
                credentials: cred.clone().into(),
                time: sign_time.into(),
                ..Default::default()
            };
            let _ = SignerV1 {}.sign(sign_ctx, &mut request);
            assert_eq!(
                format!(
                    "{method}\n1B2M2Y8AsgTpgAmY7PhCfg==\napplication/xml\n\
                     Wed, 28 Dec 2022 10:27:41 GMT\nx-oss-date:Wed, 28 Dec 2022 10:27:41 GMT\n\
                     /examplebucket/?requestPayment"
                ),
                sign_ctx.string_to_sign
            );
        }
    }

    /// The tags of a bucket share the `tagging` subresource with the tags of an object,
    /// and the subresource keeps its name in the canonicalized resource even when it
    /// carries the list of keys to delete.
    #[tokio::test]
    async fn test_auth_header_bucket_tags() {
        let cred = get_cred("ak", "sk", &[]).await;
        let sign_time: DateTime<Utc> =
            DateTime::parse_from_rfc2822("Wed, 28 Dec 2022 10:27:41 GMT")
                .unwrap()
                .into();

        for (method, query) in [
            (Method::PUT, ""),
            (Method::GET, ""),
            (Method::DELETE, ""),
            (Method::DELETE, "=k1,k3"),
        ] {
            let mut request = RequestMessage::new(
                method.clone(),
                format!("http://examplebucket.oss-cn-hangzhou.aliyuncs.com/?tagging{query}"),
            );
            request
                .insert_header("x-oss-date", "Wed, 28 Dec 2022 10:27:41 GMT")
                .unwrap();
            request
                .insert_header("Content-MD5", "1B2M2Y8AsgTpgAmY7PhCfg==")
                .unwrap();
            request
                .insert_header("Content-Type", "application/xml")
                .unwrap();
            let sign_ctx = &mut SigningContext {
                bucket: Some("examplebucket".into()),
                credentials: cred.clone().into(),
                time: sign_time.into(),
                ..Default::default()
            };
            let _ = SignerV1 {}.sign(sign_ctx, &mut request);
            assert_eq!(
                format!(
                    "{method}\n1B2M2Y8AsgTpgAmY7PhCfg==\napplication/xml\n\
                     Wed, 28 Dec 2022 10:27:41 GMT\nx-oss-date:Wed, 28 Dec 2022 10:27:41 GMT\n\
                     /examplebucket/?tagging{query}"
                ),
                sign_ctx.string_to_sign
            );
        }
    }

    /// The resource group of a bucket is managed through the `resourceGroup`
    /// subresource, which the whitelist has to carry into the canonicalized resource the
    /// way it carries `requestPayment`.
    #[tokio::test]
    async fn test_auth_header_bucket_resource_group() {
        let cred = get_cred("ak", "sk", &[]).await;
        let sign_time: DateTime<Utc> =
            DateTime::parse_from_rfc2822("Wed, 28 Dec 2022 10:27:41 GMT")
                .unwrap()
                .into();

        for method in [Method::PUT, Method::GET] {
            let mut request = RequestMessage::new(
                method.clone(),
                "http://examplebucket.oss-cn-hangzhou.aliyuncs.com/?resourceGroup".to_string(),
            );
            request
                .insert_header("x-oss-date", "Wed, 28 Dec 2022 10:27:41 GMT")
                .unwrap();
            request
                .insert_header("Content-MD5", "1B2M2Y8AsgTpgAmY7PhCfg==")
                .unwrap();
            request
                .insert_header("Content-Type", "application/xml")
                .unwrap();
            let sign_ctx = &mut SigningContext {
                bucket: Some("examplebucket".into()),
                credentials: cred.clone().into(),
                time: sign_time.into(),
                ..Default::default()
            };
            let _ = SignerV1 {}.sign(sign_ctx, &mut request);
            assert_eq!(
                format!(
                    "{method}\n1B2M2Y8AsgTpgAmY7PhCfg==\napplication/xml\n\
                     Wed, 28 Dec 2022 10:27:41 GMT\nx-oss-date:Wed, 28 Dec 2022 10:27:41 GMT\n\
                     /examplebucket/?resourceGroup"
                ),
                sign_ctx.string_to_sign
            );
        }
    }

    /// The transfer acceleration setting is managed through the `transferAcceleration`
    /// subresource, which the whitelist has to carry into the canonicalized resource the
    /// way it carries `resourceGroup`.
    #[tokio::test]
    async fn test_auth_header_bucket_transfer_acceleration() {
        let cred = get_cred("ak", "sk", &[]).await;
        let sign_time: DateTime<Utc> =
            DateTime::parse_from_rfc2822("Wed, 28 Dec 2022 10:27:41 GMT")
                .unwrap()
                .into();

        for method in [Method::PUT, Method::GET] {
            let mut request = RequestMessage::new(
                method.clone(),
                "http://examplebucket.oss-cn-hangzhou.aliyuncs.com/?transferAcceleration"
                    .to_string(),
            );
            request
                .insert_header("x-oss-date", "Wed, 28 Dec 2022 10:27:41 GMT")
                .unwrap();
            request
                .insert_header("Content-MD5", "1B2M2Y8AsgTpgAmY7PhCfg==")
                .unwrap();
            request
                .insert_header("Content-Type", "application/xml")
                .unwrap();
            let sign_ctx = &mut SigningContext {
                bucket: Some("examplebucket".into()),
                credentials: cred.clone().into(),
                time: sign_time.into(),
                ..Default::default()
            };
            let _ = SignerV1 {}.sign(sign_ctx, &mut request);
            assert_eq!(
                format!(
                    "{method}\n1B2M2Y8AsgTpgAmY7PhCfg==\napplication/xml\n\
                     Wed, 28 Dec 2022 10:27:41 GMT\nx-oss-date:Wed, 28 Dec 2022 10:27:41 GMT\n\
                     /examplebucket/?transferAcceleration"
                ),
                sign_ctx.string_to_sign
            );
        }
    }

    #[tokio::test]
    async fn test_auth_header_bucket_https_config() {
        let cred = get_cred("ak", "sk", &[]).await;
        let sign_time: DateTime<Utc> =
            DateTime::parse_from_rfc2822("Wed, 28 Dec 2022 10:27:41 GMT")
                .unwrap()
                .into();

        for method in [Method::PUT, Method::GET] {
            let mut request = RequestMessage::new(
                method.clone(),
                "http://examplebucket.oss-cn-hangzhou.aliyuncs.com/?httpsConfig".to_string(),
            );
            request
                .insert_header("x-oss-date", "Wed, 28 Dec 2022 10:27:41 GMT")
                .unwrap();
            request
                .insert_header("Content-MD5", "1B2M2Y8AsgTpgAmY7PhCfg==")
                .unwrap();
            request
                .insert_header("Content-Type", "application/xml")
                .unwrap();
            let sign_ctx = &mut SigningContext {
                bucket: Some("examplebucket".into()),
                credentials: cred.clone().into(),
                time: sign_time.into(),
                ..Default::default()
            };
            let _ = SignerV1 {}.sign(sign_ctx, &mut request);
            assert_eq!(
                format!(
                    "{method}\n1B2M2Y8AsgTpgAmY7PhCfg==\napplication/xml\n\
                     Wed, 28 Dec 2022 10:27:41 GMT\nx-oss-date:Wed, 28 Dec 2022 10:27:41 GMT\n\
                     /examplebucket/?httpsConfig"
                ),
                sign_ctx.string_to_sign
            );
        }
    }

    #[tokio::test]
    async fn test_auth_header_bucket_archive_direct_read() {
        let cred = get_cred("ak", "sk", &[]).await;
        let sign_time: DateTime<Utc> =
            DateTime::parse_from_rfc2822("Wed, 28 Dec 2022 10:27:41 GMT")
                .unwrap()
                .into();

        for method in [Method::PUT, Method::GET] {
            let mut request = RequestMessage::new(
                method.clone(),
                "http://examplebucket.oss-cn-hangzhou.aliyuncs.com/?bucketArchiveDirectRead"
                    .to_string(),
            );
            request
                .insert_header("x-oss-date", "Wed, 28 Dec 2022 10:27:41 GMT")
                .unwrap();
            request
                .insert_header("Content-MD5", "1B2M2Y8AsgTpgAmY7PhCfg==")
                .unwrap();
            request
                .insert_header("Content-Type", "application/xml")
                .unwrap();
            let sign_ctx = &mut SigningContext {
                bucket: Some("examplebucket".into()),
                credentials: cred.clone().into(),
                time: sign_time.into(),
                ..Default::default()
            };
            let _ = SignerV1 {}.sign(sign_ctx, &mut request);
            assert_eq!(
                format!(
                    "{method}\n1B2M2Y8AsgTpgAmY7PhCfg==\napplication/xml\n\
                     Wed, 28 Dec 2022 10:27:41 GMT\nx-oss-date:Wed, 28 Dec 2022 10:27:41 GMT\n\
                     /examplebucket/?bucketArchiveDirectRead"
                ),
                sign_ctx.string_to_sign
            );
        }
    }

    /// The subresource is signed at both levels, and the account-level request has no bucket to
    /// name, so its canonicalized resource is the bare host.
    #[tokio::test]
    async fn test_auth_header_public_access_block() {
        let cred = get_cred("ak", "sk", &[]).await;
        let sign_time: DateTime<Utc> =
            DateTime::parse_from_rfc2822("Wed, 28 Dec 2022 10:27:41 GMT")
                .unwrap()
                .into();

        for (uri, bucket, resource) in [
            (
                "http://oss-cn-hangzhou.aliyuncs.com/?publicAccessBlock",
                None,
                "/?publicAccessBlock",
            ),
            (
                "http://examplebucket.oss-cn-hangzhou.aliyuncs.com/?publicAccessBlock",
                Some("examplebucket"),
                "/examplebucket/?publicAccessBlock",
            ),
        ] {
            for method in [http::Method::PUT, http::Method::GET, http::Method::DELETE] {
                let mut request = RequestMessage::new(method.clone(), uri.to_string());
                request
                    .insert_header("x-oss-date", "Wed, 28 Dec 2022 10:27:41 GMT")
                    .unwrap();
                request
                    .insert_header("Content-MD5", "1B2M2Y8AsgTpgAmY7PhCfg==")
                    .unwrap();
                request
                    .insert_header("Content-Type", "application/xml")
                    .unwrap();
                let sign_ctx = &mut SigningContext {
                    bucket: bucket.map(String::from),
                    credentials: cred.clone().into(),
                    time: sign_time.into(),
                    ..Default::default()
                };
                let _ = SignerV1 {}.sign(sign_ctx, &mut request);
                assert_eq!(
                    format!(
                        "{method}\n1B2M2Y8AsgTpgAmY7PhCfg==\napplication/xml\n\
                         Wed, 28 Dec 2022 10:27:41 GMT\nx-oss-date:Wed, 28 Dec 2022 10:27:41 GMT\n\
                         {resource}"
                    ),
                    sign_ctx.string_to_sign
                );
            }
        }
    }

    #[tokio::test]
    async fn test_auth_query_case_1() {
        let cred = get_cred("ak", "sk", &[]).await;

        let mut request = RequestMessage::new(
            Method::GET,
            "http://bucket.oss-cn-hangzhou.aliyuncs.com/key?versionId=versionId".to_string(),
        );

        let sign_datetime = DateTime::parse_from_rfc2822("Sun, 12 Nov 2023 16:43:40 GMT").unwrap();
        let sign_time: DateTime<Utc> = sign_datetime.into();
        let sign_ctx = &mut SigningContext {
            bucket: Some("bucket".into()),
            key: Some("key".into()),
            credentials: cred.into(),
            time: sign_time.into(),
            auth_method_query: true,
            ..Default::default()
        };

        let _ = SignerV1 {}.sign(sign_ctx, &mut request);

        // http://bucket.oss-cn-hangzhou.aliyuncs.com/key?Expires=1699807420&OSSAccessKeyId=ak&Signature=dcLTea%2BYh9ApirQ8o8dOPqtvJXQ%3D&versionId=versionId
        let sign_url = Url::parse(request.uri.as_str()).unwrap();
        assert_eq!(
            sign_url.domain().unwrap(),
            "bucket.oss-cn-hangzhou.aliyuncs.com"
        );
        assert_eq!(sign_url.path(), "/key");
        assert_eq!(
            sign_url
                .query_pairs()
                .find(|(k, _)| k == "Expires")
                .unwrap()
                .1,
            "1699807420"
        );
        assert_eq!(
            sign_url
                .query_pairs()
                .find(|(k, _)| k == "OSSAccessKeyId")
                .unwrap()
                .1,
            "ak"
        );
        assert_eq!(
            sign_url
                .query_pairs()
                .find(|(k, _)| k == "Signature")
                .unwrap()
                .1,
            "dcLTea+Yh9ApirQ8o8dOPqtvJXQ="
        );
    }

    #[tokio::test]
    async fn test_auth_query_case_2() {
        let cred = get_cred("ak", "sk", &["token"]).await;

        let mut request = RequestMessage::new(
            Method::GET,
            "http://bucket.oss-cn-hangzhou.aliyuncs.com/key%2B123?versionId=versionId".to_string(),
        );

        let sign_datetime = DateTime::parse_from_rfc2822("Sun, 12 Nov 2023 16:56:44 GMT").unwrap();
        let sign_time: DateTime<Utc> = sign_datetime.into();
        let sign_ctx = &mut SigningContext {
            bucket: Some("bucket".into()),
            key: Some("key+123".into()),
            credentials: cred.into(),
            time: sign_time.into(),
            auth_method_query: true,
            ..Default::default()
        };

        let _ = SignerV1 {}.sign(sign_ctx, &mut request);

        // http://bucket.oss-cn-hangzhou.aliyuncs.com/key%2B123?Expires=1699808204&OSSAccessKeyId=ak&Signature=jzKYRrM5y6Br0dRFPaTGOsbrDhY%3D&security-token=token&versionId=versionId
        let sign_url = Url::parse(request.uri.as_str()).unwrap();
        assert_eq!(
            sign_url.domain().unwrap(),
            "bucket.oss-cn-hangzhou.aliyuncs.com"
        );
        assert_eq!(sign_url.path(), "/key%2B123");
        assert_eq!(
            sign_url
                .query_pairs()
                .find(|(k, _)| k == "Expires")
                .unwrap()
                .1,
            "1699808204"
        );
        assert_eq!(
            sign_url
                .query_pairs()
                .find(|(k, _)| k == "OSSAccessKeyId")
                .unwrap()
                .1,
            "ak"
        );
        assert_eq!(
            sign_url
                .query_pairs()
                .find(|(k, _)| k == "security-token")
                .unwrap()
                .1,
            "token"
        );
        assert_eq!(
            sign_url
                .query_pairs()
                .find(|(k, _)| k == "Signature")
                .unwrap()
                .1,
            "jzKYRrM5y6Br0dRFPaTGOsbrDhY="
        );
    }

    /// The canonicalized resource keeps the parameters of the whitelist, of the
    /// `x-oss-` prefix and of the sub-resource list, sorted by their decoded names,
    /// and writes a parameter without a value as a bare name. The token of the
    /// credentials replaces the one the URL already carries.
    #[tokio::test]
    async fn test_auth_query_signed_parameters() {
        let cred = get_cred("ak", "sk", &["token"]).await;

        let mut request = RequestMessage::new(
            Method::GET,
            "http://bucket.oss-cn-hangzhou.aliyuncs.com/key?uploadId=7242233&acl&\
             response-content-disposition=attachment%20filename%3Dx.txt&\
             x-oss-metadata-directive=REPLACE&param1=value1&%2Bparam1=value3&param2&\
             security-token=stale"
                .to_string(),
        );

        let sign_datetime = DateTime::parse_from_rfc2822("Sun, 12 Nov 2023 16:43:40 GMT").unwrap();
        let sign_time: DateTime<Utc> = sign_datetime.into();
        let mut sign_ctx = SigningContext {
            bucket: Some("bucket".into()),
            key: Some("key".into()),
            credentials: cred.into(),
            time: sign_time.into(),
            auth_method_query: true,
            ..Default::default()
        };

        let _ = SignerV1 {}.sign(&mut sign_ctx, &mut request);

        let sign_to_string = "GET\n\n\n1699807420\n/bucket/key?acl&\
                              response-content-disposition=attachment \
                              filename=x.txt&security-token=token&uploadId=7242233&\
                              x-oss-metadata-directive=REPLACE";
        assert_eq!(sign_to_string, sign_ctx.string_to_sign);

        let sign_url = Url::parse(request.uri.as_str()).unwrap();
        let query_value = |name: &str| {
            sign_url
                .query_pairs()
                .find(|(key, _)| key == name)
                .map(|(_, value)| value.to_string())
                .unwrap_or_default()
        };

        assert_eq!(
            1,
            sign_url
                .query_pairs()
                .filter(|(key, _)| key == "security-token")
                .count(),
            "url: {}",
            request.uri
        );
        assert_eq!("token", query_value("security-token"));
        assert_eq!("1699807420", query_value("Expires"));
        assert_eq!("/LRU347Mua3+o6fA17y/p62GNXU=", query_value("Signature"));
        assert_eq!(
            "value1",
            query_value("param1"),
            "an unsigned parameter stays in the url"
        );
    }

    #[test]
    fn test_invalid_argument() {
        let signer = SignerV1;
        let mut request = RequestMessage::new(
            Method::GET,
            "http://bucket.oss-cn-hangzhou.aliyuncs.com".to_string(),
        );

        let mut sign_ctx = SigningContext {
            credentials: None,
            ..Default::default()
        };
        let err = signer.sign(&mut sign_ctx, &mut request).unwrap_err();
        assert!(
            err.to_string()
                .contains("SigningContext.Credentials is None")
        );

        sign_ctx.credentials = Some(Credentials {
            access_key_id: "".to_string(),
            access_key_secret: "sk".to_string(),
            ..Default::default()
        });
        let err = signer.sign(&mut sign_ctx, &mut request).unwrap_err();
        assert!(
            err.to_string()
                .contains("SigningContext.Credentials is empty")
        );
    }
}
