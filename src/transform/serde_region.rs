//! Serde for region operations.

use super::{fill_common, merge_common, params, require_non_empty, take_buffered_body};
use crate::Headers;
use crate::models::{
    BucketStat, DescribeRegionsRequest, DescribeRegionsResult, DescribeRegionsResultXml,
    GetBucketLocationRequest, GetBucketLocationResult, GetBucketLocationResultXml,
    GetBucketStatRequest, GetBucketStatResult,
};
use crate::utils::EMPTY_CONTENT_MD5;
use crate::{OperationInput, OperationOutput};

pub(crate) fn from_get_bucket_location(
    request: &GetBucketLocationRequest,
) -> Result<OperationInput, Box<dyn std::error::Error + Send + Sync>> {
    require_non_empty("bucket", &request.bucket)?;
    let mut input = OperationInput {
        op_name: "GetBucketLocation".to_string(),
        method: http::Method::GET,
        bucket: request.bucket.clone(),
        parameters: params([("location", "")]),
        headers: Headers::from_iter([("Content-Type", "application/xml")]),
        ..Default::default()
    };

    // Common extension first, then typed properties (typed wins).
    merge_common(&mut input, &request.common);

    // Always carry Content-MD5; no body → empty-body digest.
    input.headers.insert("Content-MD5", EMPTY_CONTENT_MD5);

    Ok(input)
}

pub(crate) fn to_get_bucket_location(
    mut output: OperationOutput,
) -> Result<GetBucketLocationResult, Box<dyn std::error::Error + Send + Sync>> {
    let body_bytes = take_buffered_body(&mut output);
    let mut result = if body_bytes.is_empty() {
        GetBucketLocationResult::default()
    } else {
        let body_data = String::from_utf8_lossy(&body_bytes);
        let xml: GetBucketLocationResultXml = quick_xml::de::from_str(&body_data)?;
        GetBucketLocationResult {
            location_constraint: xml.location_constraint,
            ..Default::default()
        }
    };

    fill_common(&mut result.status, &mut result.headers, &mut output);

    Ok(result)
}

pub(crate) fn from_get_bucket_stat(
    request: &GetBucketStatRequest,
) -> Result<OperationInput, Box<dyn std::error::Error + Send + Sync>> {
    require_non_empty("bucket", &request.bucket)?;
    let mut input = OperationInput {
        op_name: "GetBucketStat".to_string(),
        method: http::Method::GET,
        bucket: request.bucket.clone(),
        parameters: params([("stat", "")]),
        headers: Headers::from_iter([("Content-Type", "application/xml")]),
        ..Default::default()
    };

    // Common extension first, then typed properties (typed wins).
    merge_common(&mut input, &request.common);

    // Always carry Content-MD5; no body → empty-body digest.
    input.headers.insert("Content-MD5", EMPTY_CONTENT_MD5);

    Ok(input)
}

pub(crate) fn to_get_bucket_stat(
    mut output: OperationOutput,
) -> Result<GetBucketStatResult, Box<dyn std::error::Error + Send + Sync>> {
    let body_bytes = take_buffered_body(&mut output);
    let mut result = if body_bytes.is_empty() {
        GetBucketStatResult::default()
    } else {
        let body_data = String::from_utf8_lossy(&body_bytes);
        GetBucketStatResult {
            bucket_stat: Some(quick_xml::de::from_str::<BucketStat>(&body_data)?),
            ..Default::default()
        }
    };

    fill_common(&mut result.status, &mut result.headers, &mut output);

    Ok(result)
}

pub(crate) fn from_describe_regions(
    request: &DescribeRegionsRequest,
) -> Result<OperationInput, Box<dyn std::error::Error + Send + Sync>> {
    let mut input = OperationInput {
        op_name: "DescribeRegions".to_string(),
        method: http::Method::GET,
        // The subresource doubles as the optional region filter.
        parameters: params([("regions", "")]),
        headers: Headers::from_iter([("Content-Type", "application/xml")]),
        ..Default::default()
    };

    // Common extension first, then typed properties (typed wins).
    merge_common(&mut input, &request.common);

    // Encode typed properties onto the wire (once).
    if let Some(v) = &request.regions {
        input.parameters.insert("regions".to_string(), v.clone());
    }
    // Always carry Content-MD5; no body → empty-body digest.
    input.headers.insert("Content-MD5", EMPTY_CONTENT_MD5);

    Ok(input)
}

pub(crate) fn to_describe_regions(
    mut output: OperationOutput,
) -> Result<DescribeRegionsResult, Box<dyn std::error::Error + Send + Sync>> {
    let body_bytes = take_buffered_body(&mut output);
    let mut result = if body_bytes.is_empty() {
        DescribeRegionsResult::default()
    } else {
        let body_data = String::from_utf8_lossy(&body_bytes);
        let xml: DescribeRegionsResultXml = quick_xml::de::from_str(&body_data)?;
        DescribeRegionsResult {
            region_infos: xml.region_infos,
            ..Default::default()
        }
    };

    fill_common(&mut result.status, &mut result.headers, &mut output);

    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    use bytes::Bytes;

    fn output_with_body(body: &'static str) -> OperationOutput {
        OperationOutput {
            status: 200,
            headers: Headers::from_iter([("x-oss-request-id", "id-1234")]),
            body: crate::ResponseBody::Buffered(Bytes::from(body)),
            ..Default::default()
        }
    }

    // ===== get_bucket_location =====

    #[test]
    fn from_get_bucket_location_maps_the_subresource() {
        let request = GetBucketLocationRequest {
            bucket: Some("bucket".to_string()),
            ..Default::default()
        };

        let input = from_get_bucket_location(&request).unwrap();
        assert_eq!(input.op_name, "GetBucketLocation");
        assert_eq!(input.method, http::Method::GET);
        assert_eq!(input.bucket, Some("bucket".to_string()));
        assert_eq!(
            input.parameters.get("location").map(String::as_str),
            Some("")
        );
        assert_eq!(input.headers.get("Content-Type"), Some("application/xml"));
        assert_eq!(input.headers.get("Content-MD5"), Some(EMPTY_CONTENT_MD5));
    }

    #[test]
    fn from_get_bucket_location_requires_bucket() {
        let err = from_get_bucket_location(&GetBucketLocationRequest::default())
            .expect_err("bucket is required")
            .to_string();
        assert!(err.contains("bucket"), "{err}");
    }

    #[test]
    fn to_get_bucket_location_reads_the_root_text() {
        let result = to_get_bucket_location(output_with_body(
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<LocationConstraint>oss-cn-hangzhou</LocationConstraint>",
        ))
        .unwrap();
        assert_eq!(result.location_constraint(), "oss-cn-hangzhou");
        assert_eq!(result.status(), 200);
        assert_eq!(result.headers().get("x-oss-request-id"), Some("id-1234"));
    }

    #[test]
    fn to_get_bucket_location_empty_body() {
        let mut output = OperationOutput {
            status: 200,
            ..Default::default()
        };
        output.body = crate::ResponseBody::Buffered(Bytes::from(""));

        let result = to_get_bucket_location(output).unwrap();
        assert_eq!(result.location_constraint(), "");
    }

    // ===== get_bucket_stat =====

    #[test]
    fn from_get_bucket_stat_maps_the_subresource() {
        let request = GetBucketStatRequest {
            bucket: Some("bucket".to_string()),
            ..Default::default()
        };

        let input = from_get_bucket_stat(&request).unwrap();
        assert_eq!(input.op_name, "GetBucketStat");
        assert_eq!(input.method, http::Method::GET);
        assert_eq!(input.parameters.get("stat").map(String::as_str), Some(""));
        assert_eq!(input.headers.get("Content-MD5"), Some(EMPTY_CONTENT_MD5));
    }

    #[test]
    fn from_get_bucket_stat_requires_bucket() {
        let err = from_get_bucket_stat(&GetBucketStatRequest::default())
            .expect_err("bucket is required")
            .to_string();
        assert!(err.contains("bucket"), "{err}");
    }

    #[test]
    fn to_get_bucket_stat_parses_every_field() {
        let body = "<BucketStat><Storage>1024</Storage><ObjectCount>10</ObjectCount>\
            <MultipartUploadCount>5</MultipartUploadCount><LiveChannelCount>2</LiveChannelCount>\
            <LastModifiedTime>1678886400</LastModifiedTime><StandardStorage>512</StandardStorage>\
            <StandardObjectCount>3</StandardObjectCount><InfrequentAccessStorage>256\
            </InfrequentAccessStorage><InfrequentAccessRealStorage>200\
            </InfrequentAccessRealStorage><InfrequentAccessObjectCount>2\
            </InfrequentAccessObjectCount><ArchiveStorage>128</ArchiveStorage>\
            <ArchiveRealStorage>100</ArchiveRealStorage><ArchiveObjectCount>2</ArchiveObjectCount>\
            <ColdArchiveStorage>64</ColdArchiveStorage><ColdArchiveRealStorage>50\
            </ColdArchiveRealStorage><ColdArchiveObjectCount>1</ColdArchiveObjectCount>\
            <DeepColdArchiveStorage>32</DeepColdArchiveStorage><DeepColdArchiveRealStorage>25\
            </DeepColdArchiveRealStorage><DeepColdArchiveObjectCount>1\
            </DeepColdArchiveObjectCount><MultipartPartCount>3</MultipartPartCount>\
            <MultipartPartStorage>16</MultipartPartStorage><DeleteMarkerCount>1\
            </DeleteMarkerCount><InfrequentMultipartPartCount>1</InfrequentMultipartPartCount>\
            <InfrequentMultipartPartStorage>8</InfrequentMultipartPartStorage>\
            <ArchiveMultipartPartCount>1</ArchiveMultipartPartCount><ArchiveMultipartPartStorage>4\
            </ArchiveMultipartPartStorage><ColdArchiveMultipartPartCount>1\
            </ColdArchiveMultipartPartCount><ColdArchiveMultipartPartStorage>2\
            </ColdArchiveMultipartPartStorage><DeepColdArchiveMultipartPartCount>1\
            </DeepColdArchiveMultipartPartCount><DeepColdArchiveMultipartPartStorage>1\
            </DeepColdArchiveMultipartPartStorage><StandardMultipartPartCount>1\
            </StandardMultipartPartCount><StandardMultipartPartStorage>1\
            </StandardMultipartPartStorage></BucketStat>";

        let stat = to_get_bucket_stat(output_with_body(body))
            .unwrap()
            .bucket_stat
            .unwrap();
        assert_eq!(stat.storage, Some(1024));
        assert_eq!(stat.object_count, Some(10));
        assert_eq!(stat.multipart_upload_count, Some(5));
        assert_eq!(stat.live_channel_count, Some(2));
        assert_eq!(stat.last_modified_time, Some(1678886400));
        assert_eq!(stat.standard_storage, Some(512));
        assert_eq!(stat.standard_object_count, Some(3));
        assert_eq!(stat.infrequent_access_storage, Some(256));
        assert_eq!(stat.infrequent_access_real_storage, Some(200));
        assert_eq!(stat.infrequent_access_object_count, Some(2));
        assert_eq!(stat.archive_storage, Some(128));
        assert_eq!(stat.archive_real_storage, Some(100));
        assert_eq!(stat.archive_object_count, Some(2));
        assert_eq!(stat.cold_archive_storage, Some(64));
        assert_eq!(stat.cold_archive_real_storage, Some(50));
        assert_eq!(stat.cold_archive_object_count, Some(1));
        assert_eq!(stat.deep_cold_archive_storage, Some(32));
        assert_eq!(stat.deep_cold_archive_real_storage, Some(25));
        assert_eq!(stat.deep_cold_archive_object_count, Some(1));
        assert_eq!(stat.multipart_part_count, Some(3));
        assert_eq!(stat.multipart_part_storage, Some(16));
        assert_eq!(stat.delete_marker_count, Some(1));
        assert_eq!(stat.infrequent_multipart_part_count, Some(1));
        assert_eq!(stat.infrequent_multipart_part_storage, Some(8));
        assert_eq!(stat.archive_multipart_part_count, Some(1));
        assert_eq!(stat.archive_multipart_part_storage, Some(4));
        assert_eq!(stat.cold_archive_multipart_part_count, Some(1));
        assert_eq!(stat.cold_archive_multipart_part_storage, Some(2));
        assert_eq!(stat.deep_cold_archive_multipart_part_count, Some(1));
        assert_eq!(stat.deep_cold_archive_multipart_part_storage, Some(1));
        assert_eq!(stat.standard_multipart_part_count, Some(1));
        assert_eq!(stat.standard_multipart_part_storage, Some(1));
    }

    #[test]
    fn to_get_bucket_stat_tolerates_missing_counters() {
        let result = to_get_bucket_stat(output_with_body(
            "<BucketStat><Storage>7</Storage></BucketStat>",
        ))
        .unwrap()
        .bucket_stat
        .unwrap();
        assert_eq!(result.storage, Some(7));
        assert_eq!(result.object_count, None);
    }

    #[test]
    fn to_get_bucket_stat_rejects_malformed_xml() {
        to_get_bucket_stat(output_with_body("<bad")).expect_err("malformed body");
    }

    // ===== describe_regions =====

    #[test]
    fn from_describe_regions_maps_the_region_filter() {
        let input = from_describe_regions(&DescribeRegionsRequest::default()).unwrap();
        assert_eq!(input.op_name, "DescribeRegions");
        assert_eq!(input.method, http::Method::GET);
        assert_eq!(input.bucket, None);
        assert_eq!(
            input.parameters.get("regions").map(String::as_str),
            Some("")
        );
        assert_eq!(input.headers.get("Content-MD5"), Some(EMPTY_CONTENT_MD5));

        let request = DescribeRegionsRequest {
            regions: Some("oss-cn-hangzhou".to_string()),
            ..Default::default()
        };
        let input = from_describe_regions(&request).unwrap();
        assert_eq!(
            input.parameters.get("regions").map(String::as_str),
            Some("oss-cn-hangzhou")
        );
    }

    #[test]
    fn to_describe_regions_parses_every_region() {
        let body = "<RegionInfoList><RegionInfo><Region>oss-cn-hangzhou</Region>\
            <InternetEndpoint>oss-cn-hangzhou.aliyuncs.com</InternetEndpoint>\
            <InternalEndpoint>oss-cn-hangzhou-internal.aliyuncs.com</InternalEndpoint>\
            <AccelerateEndpoint>oss-accelerate.aliyuncs.com</AccelerateEndpoint></RegionInfo>\
            <RegionInfo><Region>oss-cn-shanghai</Region>\
            <InternetEndpoint>oss-cn-shanghai.aliyuncs.com</InternetEndpoint></RegionInfo>\
            </RegionInfoList>";

        let result = to_describe_regions(output_with_body(body)).unwrap();
        assert_eq!(result.region_infos().len(), 2);
        assert_eq!(
            result.region_infos()[0].region.as_deref(),
            Some("oss-cn-hangzhou")
        );
        assert_eq!(
            result.region_infos()[0].internet_endpoint.as_deref(),
            Some("oss-cn-hangzhou.aliyuncs.com")
        );
        assert_eq!(
            result.region_infos()[0].internal_endpoint.as_deref(),
            Some("oss-cn-hangzhou-internal.aliyuncs.com")
        );
        assert_eq!(
            result.region_infos()[0].accelerate_endpoint.as_deref(),
            Some("oss-accelerate.aliyuncs.com")
        );
        assert_eq!(
            result.region_infos()[1].region.as_deref(),
            Some("oss-cn-shanghai")
        );
        assert_eq!(
            result.region_infos()[1].internet_endpoint.as_deref(),
            Some("oss-cn-shanghai.aliyuncs.com")
        );
        assert_eq!(result.region_infos()[1].internal_endpoint, None);
        assert_eq!(result.status(), 200);
    }

    #[test]
    fn to_describe_regions_empty_list() {
        let result =
            to_describe_regions(output_with_body("<RegionInfoList></RegionInfoList>")).unwrap();
        assert!(result.region_infos().is_empty());
    }

    #[test]
    fn to_describe_regions_rejects_malformed_xml() {
        to_describe_regions(output_with_body("ERROR")).expect_err("malformed body");
    }
}
