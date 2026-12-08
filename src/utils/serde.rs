use chrono::{DateTime, SecondsFormat, Utc};

/// Parses an HTTP-date timestamp from a response header.
///
/// OSS renders `Last-Modified`, `Date` and the other timestamp headers with the
/// RFC1123 form required by HTTP/1.1, for example `Fri, 13 Nov 2015 14:47:53
/// GMT`. [`chrono`] also accepts the equivalent `+0000` offset and the two
/// obsolete one/two-digit day forms, so a single call covers what the service
/// and intermediate proxies may return.
///
/// ```
/// # use alibabacloud_oss_sdk_rust_v2::utils::parse_http_date;
/// let time = parse_http_date("Fri, 13 Nov 2015 14:47:53 GMT").unwrap();
/// assert_eq!(time.to_rfc3339(), "2015-11-13T14:47:53+00:00");
/// assert!(parse_http_date("not a date").is_none());
/// ```
pub fn parse_http_date(value: &str) -> Option<DateTime<Utc>> {
    if let Ok(timestamp) = DateTime::parse_from_rfc2822(value) {
        return Some(timestamp.into());
    }

    // Older senders spell the zero offset " UTC", which chrono's RFC 1123 reader
    // does not recognize (it knows "GMT" and the numeric forms).
    let value = value.strip_suffix(" UTC")?;
    DateTime::parse_from_rfc2822(&format!("{value} GMT"))
        .ok()
        .map(|timestamp| timestamp.into())
}

/// Formats a timestamp as the RFC1123 GMT HTTP-date used by the conditional
/// request headers (`If-Modified-Since`, `If-Unmodified-Since` and their
/// `x-oss-copy-source-if-*` counterparts).
///
/// Those headers are carried as `String` so the caller decides the exact value
/// sent on the wire; this helper only removes the formatting chore.
///
/// ```
/// # use alibabacloud_oss_sdk_rust_v2::utils::{format_http_date, parse_http_date};
/// let time = parse_http_date("Fri, 13 Nov 2015 14:47:53 GMT").unwrap();
/// assert_eq!(format_http_date(&time), "Fri, 13 Nov 2015 14:47:53 GMT");
/// ```
pub fn format_http_date(time: &DateTime<Utc>) -> String {
    time.format("%a, %d %b %Y %H:%M:%S GMT").to_string()
}

/// Serializes an XML-body timestamp as the RFC3339 form OSS returns
/// (`2015-11-13T14:47:53Z`).
///
/// Use it as `#[serde(with = "option_time_rfc3339_serde")]` on
/// `Option<DateTime<Utc>>` model fields. Sub-second precision is dropped on the
/// way out, matching what the service itself emits for the listing elements.
/// Timestamps that travel in headers are read lazily through
/// [`parse_http_date`] instead of a serde module.
pub mod option_time_rfc3339_serde {
    use super::*;
    use serde::{Deserialize, Deserializer, Serializer};

    pub fn serialize<S>(
        option_time: &Option<DateTime<Utc>>,
        serializer: S,
    ) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        match option_time {
            Some(t) => serializer.serialize_some(&t.to_rfc3339_opts(SecondsFormat::Secs, true)),
            None => serializer.serialize_none(),
        }
    }

    pub fn deserialize<'de, D>(deserializer: D) -> Result<Option<DateTime<Utc>>, D::Error>
    where
        D: Deserializer<'de>,
    {
        let option_string = Option::<String>::deserialize(deserializer)?;
        match option_string {
            Some(s) => Ok(Some(
                DateTime::parse_from_rfc3339(&s)
                    .map_err(serde::de::Error::custom)?
                    .into(),
            )),
            None => Ok(None),
        }
    }
}

pub mod bucket_properties_de {
    use serde::{Deserialize, Deserializer};

    use crate::models::BucketProperties;

    pub fn deserialize<'de, D>(deserializer: D) -> Result<Vec<BucketProperties>, D::Error>
    where
        D: Deserializer<'de>,
    {
        #[derive(Deserialize)]
        struct Wrapper {
            #[serde(rename = "Bucket", default)]
            buckets: Vec<BucketProperties>,
        }

        Wrapper::deserialize(deserializer).map(|w| w.buckets)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_http_date_accepts_the_wire_forms() {
        let expected = DateTime::parse_from_rfc3339("2015-11-13T14:47:53Z")
            .unwrap()
            .into();
        assert_eq!(
            parse_http_date("Fri, 13 Nov 2015 14:47:53 GMT"),
            Some(expected)
        );
        assert_eq!(
            parse_http_date("Fri, 13 Nov 2015 14:47:53 +0000"),
            Some(expected)
        );
        assert_eq!(
            parse_http_date("Fri, 13 Nov 2015 14:47:53 UTC"),
            Some(expected)
        );
        assert_eq!(parse_http_date(""), None);
        assert_eq!(parse_http_date("2015-11-13T14:47:53Z"), None);
    }

    #[test]
    fn format_http_date_matches_the_canonical_form() {
        let time = DateTime::parse_from_rfc3339("2015-11-03T10:52:12Z")
            .unwrap()
            .into();
        assert_eq!(format_http_date(&time), "Tue, 03 Nov 2015 10:52:12 GMT");
    }

    #[test]
    fn http_date_round_trips() {
        let time = DateTime::parse_from_rfc3339("1994-11-06T08:49:37Z")
            .unwrap()
            .into();
        assert_eq!(parse_http_date(&format_http_date(&time)), Some(time));
    }
}
