//! Region operations: bucket location, bucket stat and the region list.

use super::RequestCommon;
use crate::Headers;
use serde::Deserialize;
use std::collections::HashMap;

// ===== get_bucket_location =====

/// Request for [`Client::get_bucket_location`](crate::client::Client::get_bucket_location).
///
/// Typed property fields plus a [`RequestCommon`] extension bag. Construct it
/// literally or assign the fields directly; reach new OSS features through
/// `set_header`/`set_parameter`.
///
/// Chain the setters to build a request:
///
/// ```
/// use alibabacloud_oss_v2::models::GetBucketLocationRequest;
///
/// let request = GetBucketLocationRequest::default()
///     .with_bucket("example-bucket");
/// ```
#[derive(Default)]
pub struct GetBucketLocationRequest {
    /// The name of the bucket.
    pub bucket: Option<String>,
    /// Common extension bag (custom headers / query parameters).
    pub common: RequestCommon,
}

impl GetBucketLocationRequest {
    /// Returns the custom HTTP headers sent with the request.
    #[inline]
    pub fn get_headers(&self) -> &HashMap<String, String> {
        &self.common.headers
    }

    /// Returns the custom URL query parameters sent with the request.
    #[inline]
    pub fn get_parameters(&self) -> &HashMap<String, String> {
        &self.common.parameters
    }

    /// Adds or overwrites a custom HTTP header. Keys are stored verbatim here;
    /// header names are normalized (case-insensitive) when merged into the input.
    #[inline]
    pub fn set_header(&mut self, name: impl Into<String>, value: impl Into<String>) -> &mut Self {
        self.common.headers.insert(name.into(), value.into());
        self
    }

    /// Adds or overwrites a custom URL query parameter. Query parameter keys
    /// are case-sensitive: the key is stored exactly as given.
    #[inline]
    pub fn set_parameter(
        &mut self,
        name: impl Into<String>,
        value: impl Into<String>,
    ) -> &mut Self {
        self.common.parameters.insert(name.into(), value.into());
        self
    }
}

impl GetBucketLocationRequest {
    #[inline]
    pub fn with_bucket(mut self, bucket: impl Into<String>) -> Self {
        self.bucket = Some(bucket.into());
        self
    }
}

/// The XML wire-format body of the GetBucketLocation response.
///
/// Used only by the transform layer for deserialization; read the parsed
/// value through [`GetBucketLocationResult`].
#[derive(Debug, Default, Deserialize)]
pub struct GetBucketLocationResultXml {
    /// The location constraint, carried as the text of the root
    /// `<LocationConstraint>` element.
    #[serde(rename = "$text")]
    pub location_constraint: Option<String>,
}

/// The result for the GetBucketLocation operation.
///
/// The getters collapse a missing value to `""`.
#[derive(Debug, Default)]
pub struct GetBucketLocationResult {
    /// The location constraint of the bucket, e.g. `oss-cn-hangzhou`.
    pub(crate) location_constraint: Option<String>,

    pub(crate) status: i32,

    pub(crate) headers: Headers,
}

impl GetBucketLocationResult {
    /// The HTTP status code of the response (e.g. 200, 204), or `0` when
    /// not set.
    #[inline]
    pub fn status(&self) -> i32 {
        self.status
    }

    /// The HTTP headers of the response.
    #[inline]
    pub fn headers(&self) -> &Headers {
        &self.headers
    }

    /// The location constraint of the bucket, e.g. `oss-cn-hangzhou`, or `""`
    /// when the server did not return one.
    #[inline]
    pub fn location_constraint(&self) -> &str {
        self.location_constraint.as_deref().unwrap_or("")
    }
}

// ===== get_bucket_stat =====

/// Request for [`Client::get_bucket_stat`](crate::client::Client::get_bucket_stat).
///
/// Typed property fields plus a [`RequestCommon`] extension bag. Construct it
/// literally or assign the fields directly; reach new OSS features through
/// `set_header`/`set_parameter`.
///
/// Chain the setters to build a request:
///
/// ```
/// use alibabacloud_oss_v2::models::GetBucketStatRequest;
///
/// let request = GetBucketStatRequest::default()
///     .with_bucket("example-bucket");
/// ```
#[derive(Default)]
pub struct GetBucketStatRequest {
    /// The name of the bucket.
    pub bucket: Option<String>,
    /// Common extension bag (custom headers / query parameters).
    pub common: RequestCommon,
}

impl GetBucketStatRequest {
    /// Returns the custom HTTP headers sent with the request.
    #[inline]
    pub fn get_headers(&self) -> &HashMap<String, String> {
        &self.common.headers
    }

    /// Returns the custom URL query parameters sent with the request.
    #[inline]
    pub fn get_parameters(&self) -> &HashMap<String, String> {
        &self.common.parameters
    }

    /// Adds or overwrites a custom HTTP header. Keys are stored verbatim here;
    /// header names are normalized (case-insensitive) when merged into the input.
    #[inline]
    pub fn set_header(&mut self, name: impl Into<String>, value: impl Into<String>) -> &mut Self {
        self.common.headers.insert(name.into(), value.into());
        self
    }

    /// Adds or overwrites a custom URL query parameter. Query parameter keys
    /// are case-sensitive: the key is stored exactly as given.
    #[inline]
    pub fn set_parameter(
        &mut self,
        name: impl Into<String>,
        value: impl Into<String>,
    ) -> &mut Self {
        self.common.parameters.insert(name.into(), value.into());
        self
    }
}

impl GetBucketStatRequest {
    #[inline]
    pub fn with_bucket(mut self, bucket: impl Into<String>) -> Self {
        self.bucket = Some(bucket.into());
        self
    }
}

/// The storage usage and object counts of a bucket, deserialized straight from
/// the `<BucketStat>` body of the GetBucketStat response.
///
/// Counters of a storage class the bucket never used may be absent.
#[derive(Debug, Default, Deserialize)]
pub struct BucketStat {
    /// The storage usage of the bucket. Unit: bytes.
    #[serde(rename = "Storage")]
    pub storage: Option<i64>,

    /// The number of objects in the bucket.
    #[serde(rename = "ObjectCount")]
    pub object_count: Option<i64>,

    /// The number of multipart upload tasks that have been initiated but are not
    /// completed or canceled.
    #[serde(rename = "MultipartUploadCount")]
    pub multipart_upload_count: Option<i64>,

    /// The number of LiveChannels in the bucket.
    #[serde(rename = "LiveChannelCount")]
    pub live_channel_count: Option<i64>,

    /// The time when the obtained information was last modified. The value of
    /// this parameter is a UNIX timestamp. Unit: seconds.
    #[serde(rename = "LastModifiedTime")]
    pub last_modified_time: Option<i64>,

    /// The storage usage of Standard objects in the bucket. Unit: bytes.
    #[serde(rename = "StandardStorage")]
    pub standard_storage: Option<i64>,

    /// The number of Standard objects in the bucket.
    #[serde(rename = "StandardObjectCount")]
    pub standard_object_count: Option<i64>,

    /// The billed storage usage of Infrequent Access (IA) objects in the bucket.
    /// Unit: bytes.
    #[serde(rename = "InfrequentAccessStorage")]
    pub infrequent_access_storage: Option<i64>,

    /// The actual storage usage of IA objects in the bucket. Unit: bytes.
    #[serde(rename = "InfrequentAccessRealStorage")]
    pub infrequent_access_real_storage: Option<i64>,

    /// The number of IA objects in the bucket.
    #[serde(rename = "InfrequentAccessObjectCount")]
    pub infrequent_access_object_count: Option<i64>,

    /// The billed storage usage of Archive objects in the bucket. Unit: bytes.
    #[serde(rename = "ArchiveStorage")]
    pub archive_storage: Option<i64>,

    /// The actual storage usage of Archive objects in the bucket. Unit: bytes.
    #[serde(rename = "ArchiveRealStorage")]
    pub archive_real_storage: Option<i64>,

    /// The number of Archive objects in the bucket.
    #[serde(rename = "ArchiveObjectCount")]
    pub archive_object_count: Option<i64>,

    /// The billed storage usage of Cold Archive objects in the bucket. Unit:
    /// bytes.
    #[serde(rename = "ColdArchiveStorage")]
    pub cold_archive_storage: Option<i64>,

    /// The actual storage usage of Cold Archive objects in the bucket. Unit:
    /// bytes.
    #[serde(rename = "ColdArchiveRealStorage")]
    pub cold_archive_real_storage: Option<i64>,

    /// The number of Cold Archive objects in the bucket.
    #[serde(rename = "ColdArchiveObjectCount")]
    pub cold_archive_object_count: Option<i64>,

    /// The billed storage usage of Deep Cold Archive objects in the bucket.
    /// Unit: bytes.
    #[serde(rename = "DeepColdArchiveStorage")]
    pub deep_cold_archive_storage: Option<i64>,

    /// The actual storage usage of Deep Cold Archive objects in the bucket.
    /// Unit: bytes.
    #[serde(rename = "DeepColdArchiveRealStorage")]
    pub deep_cold_archive_real_storage: Option<i64>,

    /// The number of Deep Cold Archive objects in the bucket.
    #[serde(rename = "DeepColdArchiveObjectCount")]
    pub deep_cold_archive_object_count: Option<i64>,

    /// The number of multipart parts in the bucket.
    #[serde(rename = "MultipartPartCount")]
    pub multipart_part_count: Option<i64>,

    /// The storage usage of multipart parts in the bucket. Unit: bytes.
    #[serde(rename = "MultipartPartStorage")]
    pub multipart_part_storage: Option<i64>,

    /// The number of delete markers in the bucket.
    #[serde(rename = "DeleteMarkerCount")]
    pub delete_marker_count: Option<i64>,

    /// The number of Standard multipart parts in the bucket.
    #[serde(rename = "StandardMultipartPartCount")]
    pub standard_multipart_part_count: Option<i64>,

    /// The storage usage of Standard multipart parts in the bucket. Unit: bytes.
    #[serde(rename = "StandardMultipartPartStorage")]
    pub standard_multipart_part_storage: Option<i64>,

    /// The number of IA multipart parts in the bucket.
    #[serde(rename = "InfrequentMultipartPartCount")]
    pub infrequent_multipart_part_count: Option<i64>,

    /// The storage usage of IA multipart parts in the bucket. Unit: bytes.
    #[serde(rename = "InfrequentMultipartPartStorage")]
    pub infrequent_multipart_part_storage: Option<i64>,

    /// The number of Archive multipart parts in the bucket.
    #[serde(rename = "ArchiveMultipartPartCount")]
    pub archive_multipart_part_count: Option<i64>,

    /// The storage usage of Archive multipart parts in the bucket. Unit: bytes.
    #[serde(rename = "ArchiveMultipartPartStorage")]
    pub archive_multipart_part_storage: Option<i64>,

    /// The number of Cold Archive multipart parts in the bucket.
    #[serde(rename = "ColdArchiveMultipartPartCount")]
    pub cold_archive_multipart_part_count: Option<i64>,

    /// The storage usage of Cold Archive multipart parts in the bucket. Unit:
    /// bytes.
    #[serde(rename = "ColdArchiveMultipartPartStorage")]
    pub cold_archive_multipart_part_storage: Option<i64>,

    /// The number of Deep Cold Archive multipart parts in the bucket.
    #[serde(rename = "DeepColdArchiveMultipartPartCount")]
    pub deep_cold_archive_multipart_part_count: Option<i64>,

    /// The storage usage of Deep Cold Archive multipart parts in the bucket.
    /// Unit: bytes.
    #[serde(rename = "DeepColdArchiveMultipartPartStorage")]
    pub deep_cold_archive_multipart_part_storage: Option<i64>,
}

/// The result for the GetBucketStat operation.
#[derive(Debug, Default)]
pub struct GetBucketStatResult {
    /// The container that stores the bucket statistics.
    pub(crate) bucket_stat: Option<BucketStat>,

    pub(crate) status: i32,

    pub(crate) headers: Headers,
}

impl GetBucketStatResult {
    /// The HTTP status code of the response (e.g. 200, 204), or `0` when
    /// not set.
    #[inline]
    pub fn status(&self) -> i32 {
        self.status
    }

    /// The HTTP headers of the response.
    #[inline]
    pub fn headers(&self) -> &Headers {
        &self.headers
    }

    /// The bucket statistics, or `None` when the server returned no body.
    #[inline]
    pub fn bucket_stat(&self) -> Option<&BucketStat> {
        self.bucket_stat.as_ref()
    }
}

// ===== describe_regions =====

/// Request for [`Client::describe_regions`](crate::client::Client::describe_regions).
///
/// Typed property fields plus a [`RequestCommon`] extension bag. Construct it
/// literally or assign the fields directly; reach new OSS features through
/// `set_header`/`set_parameter`.
///
/// Chain the setters to build a request:
///
/// ```
/// use alibabacloud_oss_v2::models::DescribeRegionsRequest;
///
/// let request = DescribeRegionsRequest::default()
///     .with_regions("oss-cn-hangzhou");
/// ```
#[derive(Default)]
pub struct DescribeRegionsRequest {
    /// The region ID that the query is limited to, e.g. `oss-cn-hangzhou`.
    pub regions: Option<String>,
    /// Common extension bag (custom headers / query parameters).
    pub common: RequestCommon,
}

impl DescribeRegionsRequest {
    /// Returns the custom HTTP headers sent with the request.
    #[inline]
    pub fn get_headers(&self) -> &HashMap<String, String> {
        &self.common.headers
    }

    /// Returns the custom URL query parameters sent with the request.
    #[inline]
    pub fn get_parameters(&self) -> &HashMap<String, String> {
        &self.common.parameters
    }

    /// Adds or overwrites a custom HTTP header. Keys are stored verbatim here;
    /// header names are normalized (case-insensitive) when merged into the input.
    #[inline]
    pub fn set_header(&mut self, name: impl Into<String>, value: impl Into<String>) -> &mut Self {
        self.common.headers.insert(name.into(), value.into());
        self
    }

    /// Adds or overwrites a custom URL query parameter. Query parameter keys
    /// are case-sensitive: the key is stored exactly as given.
    #[inline]
    pub fn set_parameter(
        &mut self,
        name: impl Into<String>,
        value: impl Into<String>,
    ) -> &mut Self {
        self.common.parameters.insert(name.into(), value.into());
        self
    }
}

impl DescribeRegionsRequest {
    #[inline]
    pub fn with_regions(mut self, regions: impl Into<String>) -> Self {
        self.regions = Some(regions.into());
        self
    }
}

/// The container that stores the information about a region, from the
/// `<RegionInfo>` elements of the DescribeRegions response.
#[derive(Debug, Default, Deserialize)]
pub struct RegionInfo {
    /// The region ID.
    #[serde(rename = "Region")]
    pub region: Option<String>,

    /// The public endpoint of the region.
    #[serde(rename = "InternetEndpoint")]
    pub internet_endpoint: Option<String>,

    /// The internal endpoint of the region.
    #[serde(rename = "InternalEndpoint")]
    pub internal_endpoint: Option<String>,

    /// The acceleration endpoint of the region.
    #[serde(rename = "AccelerateEndpoint")]
    pub accelerate_endpoint: Option<String>,
}

/// The XML wire-format body of the DescribeRegions response.
///
/// Used only by the transform layer for deserialization; read the parsed
/// values through [`DescribeRegionsResult`].
#[derive(Debug, Default, Deserialize)]
pub struct DescribeRegionsResultXml {
    /// The container that stores the information about each region.
    #[serde(rename = "RegionInfo", default)]
    pub region_infos: Vec<RegionInfo>,
}

/// The result for the DescribeRegions operation.
#[derive(Debug, Default)]
pub struct DescribeRegionsResult {
    /// The container that stores the information about the regions.
    pub(crate) region_infos: Vec<RegionInfo>,

    pub(crate) status: i32,

    pub(crate) headers: Headers,
}

impl DescribeRegionsResult {
    /// The HTTP status code of the response (e.g. 200, 204), or `0` when
    /// not set.
    #[inline]
    pub fn status(&self) -> i32 {
        self.status
    }

    /// The HTTP headers of the response.
    #[inline]
    pub fn headers(&self) -> &Headers {
        &self.headers
    }

    /// The information about the regions the service returned.
    #[inline]
    pub fn region_infos(&self) -> &Vec<RegionInfo> {
        &self.region_infos
    }
}
