//! Paginators, seen through the public client with a scripted transport.

use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

use alibabacloud_oss_sdk_rust_v2::client::Client;
use alibabacloud_oss_sdk_rust_v2::config::Config;
use alibabacloud_oss_sdk_rust_v2::credential::StaticCredentialsProvider;
use alibabacloud_oss_sdk_rust_v2::models::{
    ListBucketsRequest, ListMultipartUploadsRequest, ListObjectVersionsRequest,
    ListObjectsV2Request, ListPartsRequest,
};
use alibabacloud_oss_sdk_rust_v2::paginator::Paginator;
use alibabacloud_oss_sdk_rust_v2::transport::{
    HttpTransport, RequestMessage, RequestOptions, ResponseBody, ResponseMessage,
};
use alibabacloud_oss_sdk_rust_v2::{ClientError, OperationOptions};
use async_trait::async_trait;
use bytes::Bytes;
use futures_util::{StreamExt, TryStreamExt};
use http::StatusCode;

/// Answers with the next scripted status/body and records the URL of every
/// request, which is where the page cursor travels.
struct Scripted {
    pages: Mutex<VecDeque<(u16, String)>>,
    urls: Mutex<Vec<String>>,
}

impl Scripted {
    fn new(pages: Vec<(u16, String)>) -> Arc<Self> {
        Arc::new(Self {
            pages: Mutex::new(pages.into()),
            urls: Mutex::new(Vec::new()),
        })
    }

    /// The URL of each request, in order.
    fn urls(&self) -> Vec<String> {
        self.urls.lock().unwrap().clone()
    }
}

#[async_trait]
impl HttpTransport for Scripted {
    async fn send(
        &self,
        request: &mut RequestMessage,
        _options: &RequestOptions,
    ) -> Result<ResponseMessage, Box<dyn std::error::Error + Send + Sync>> {
        let (status, body) = self
            .pages
            .lock()
            .unwrap()
            .pop_front()
            .expect("the paginator sent more requests than scripted");
        self.urls.lock().unwrap().push(request.uri.clone());

        Ok(ResponseMessage {
            status: StatusCode::from_u16(status).unwrap(),
            headers: http::HeaderMap::new(),
            body: ResponseBody::Buffered(Bytes::from(body)),
            request_target: request.request_target(),
        })
    }
}

fn client_with(transport: Arc<Scripted>) -> Client {
    let config = Config::default()
        .with_region("cn-hangzhou")
        .with_credentials_provider(Arc::new(StaticCredentialsProvider::new("ak", "sk", &[])))
        .with_retry_max_attempts(2)
        .with_http_transport(transport);
    Client::new(&config).unwrap()
}

fn page(keys: &[&str], truncated: bool, token: &str) -> String {
    let contents: String = keys
        .iter()
        .map(|key| format!("<Contents><Key>{key}</Key></Contents>"))
        .collect();
    let token = if token.is_empty() {
        String::new()
    } else {
        format!("<NextContinuationToken>{token}</NextContinuationToken>")
    };
    format!(
        "<ListBucketResult><Name>bucket</Name><IsTruncated>{truncated}</IsTruncated>{token}{contents}</ListBucketResult>"
    )
}

/// A request carries no cursor, so each paginator starts where the caller did.
fn list_v2() -> ListObjectsV2Request {
    ListObjectsV2Request {
        bucket: Some("bucket".to_string()),
        ..Default::default()
    }
}

#[tokio::test]
async fn next_page_carries_the_continuation_token() {
    let transport = Scripted::new(vec![
        (200, page(&["one"], true, "two")),
        (200, page(&["two"], false, "")),
    ]);
    let client = client_with(transport.clone());
    let mut paginator = client.paginator(ListObjectsV2Request {
        bucket: Some("bucket".to_string()),
        max_keys: Some(1),
        ..Default::default()
    });

    let first = paginator.next_page().await.unwrap();
    assert_eq!(first.contents()[0].key.as_deref(), Some("one"));
    let second = paginator.next_page().await.unwrap();
    assert_eq!(second.contents()[0].key.as_deref(), Some("two"));

    // The page size came from the request, and the cursor from the previous page.
    assert!(transport.urls()[0].contains("max-keys=1"));
    assert!(!transport.urls()[0].contains("continuation-token"));
    assert!(transport.urls()[1].contains("continuation-token=two"));

    // The listing is over, and a call past its end reports that without a request.
    assert!(!paginator.has_next());
    let err = paginator.next_page().await.unwrap_err();
    assert!(
        err.downcast_ref::<ClientError>()
            .is_some_and(|e| e.code() == "NoMorePages"),
        "{err}"
    );
    assert_eq!(transport.urls().len(), 2);
}

/// A failed page has no confirmed cursor, so the paginator does not consume it.
#[tokio::test]
async fn next_page_asks_a_failed_page_again() {
    let transport = Scripted::new(vec![
        (200, page(&["one"], true, "two")),
        (403, "<Error><Code>AccessDenied</Code></Error>".to_string()),
        (200, page(&["two"], false, "")),
    ]);
    let client = client_with(transport.clone());
    let mut paginator = client.paginator(list_v2());

    paginator.next_page().await.unwrap();
    let err = paginator.next_page().await.unwrap_err().to_string();
    assert!(err.contains("AccessDenied"), "{err}");
    // A 403 is not retryable, so the failed page costs exactly one request.
    assert_eq!(transport.urls().len(), 2);

    // The walk resumes from the cursor of the page that failed.
    assert!(paginator.has_next());
    let page = paginator.next_page().await.unwrap();
    assert_eq!(page.contents()[0].key.as_deref(), Some("two"));
    assert!(transport.urls()[1].contains("continuation-token=two"));
    assert!(transport.urls()[2].contains("continuation-token=two"));

    // Only a page that reports no truncation ends the walk.
    assert!(!paginator.has_next());
    assert_eq!(transport.urls().len(), 3);
}

/// The stream yields each page as a `Result`, so the `try_*` combinators report a
/// failed page instead of ending the walk silently, and the page stays unread.
#[tokio::test]
async fn stream_reports_a_failed_page_and_leaves_it_unread() {
    let transport = Scripted::new(vec![
        (200, page(&["one"], true, "two")),
        (403, "<Error><Code>AccessDenied</Code></Error>".to_string()),
        (200, page(&["two"], false, "")),
    ]);
    let client = client_with(transport.clone());
    let mut paginator = client.paginator(list_v2());

    let mut stream = paginator.stream();
    stream.try_next().await.unwrap().unwrap();
    let err = stream.try_next().await.unwrap_err().to_string();
    assert!(err.contains("AccessDenied"), "{err}");

    // The stream stops there instead of asking for the same page on every poll,
    // so a consumer that ignores the item cannot spin on a page that keeps failing.
    assert!(stream.try_next().await.unwrap().is_none());
    drop(stream);

    // The cursor never moved, so the walk still sits on the failed page.
    let page = paginator.next_page().await.unwrap();
    assert_eq!(page.contents()[0].key.as_deref(), Some("two"));
    assert!(transport.urls()[2].contains("continuation-token=two"));
}

/// A stream is iterator-shaped, so a finished paginator hands out an empty one rather
/// than reporting `NoMorePages` the way `next_page` does.
#[tokio::test]
async fn stream_after_the_listing_ends_is_empty() {
    let transport = Scripted::new(vec![
        (200, page(&["one"], true, "two")),
        (200, page(&["two"], false, "")),
    ]);
    let client = client_with(transport.clone());
    let mut paginator = client.paginator(list_v2());

    let pages = paginator.stream().try_collect::<Vec<_>>().await.unwrap();
    assert_eq!(pages.len(), 2);
    assert!(!paginator.has_next());

    // No request is scripted past this point, so a stream that polled anyway would trip.
    let mut stream = paginator.stream();
    assert!(stream.try_next().await.unwrap().is_none());
    drop(stream);
    assert_eq!(transport.urls().len(), 2);
}

/// The stream that reported the failure is over, but the walk is not: a new stream
/// picks the listing up at the page that failed.
#[tokio::test]
async fn stream_can_be_rebuilt_after_a_failed_page() {
    let transport = Scripted::new(vec![
        (200, page(&["one"], true, "two")),
        (403, "<Error><Code>AccessDenied</Code></Error>".to_string()),
        (200, page(&["two"], false, "")),
    ]);
    let client = client_with(transport.clone());
    let mut paginator = client.paginator(list_v2());

    let mut first = paginator.stream();
    assert!(first.try_next().await.unwrap().is_some());
    let err = first.try_next().await.unwrap_err().to_string();
    assert!(err.contains("AccessDenied"), "{err}");
    drop(first);

    let mut again = paginator.stream();
    let page = again
        .try_next()
        .await
        .unwrap()
        .expect("the failed page is asked again");
    assert_eq!(page.contents()[0].key.as_deref(), Some("two"));
    assert!(transport.urls()[2].contains("continuation-token=two"));
    assert!(again.try_next().await.unwrap().is_none());
}

#[tokio::test]
async fn stream_yields_the_same_pages_as_next_page() {
    let transport = Scripted::new(vec![
        (200, page(&["one"], true, "two")),
        (200, page(&["two"], true, "three")),
        (200, page(&["three"], false, "")),
    ]);
    let client = client_with(transport.clone());
    let mut paginator = client.paginator(list_v2());

    let pages = paginator.stream().try_collect::<Vec<_>>().await.unwrap();
    let keys: Vec<String> = pages
        .iter()
        .flat_map(|page| page.contents().iter().filter_map(|obj| obj.key.clone()))
        .collect();
    assert_eq!(keys, vec!["one", "two", "three"]);
    assert_eq!(transport.urls().len(), 3);
}

/// Because the stream borrows the paginator, an early `break` hands it back
/// instead of stranding the cursor inside a dropped stream.
#[tokio::test]
async fn stream_can_stop_early_and_next_page_continues() {
    let transport = Scripted::new(vec![
        (200, page(&["one"], true, "two")),
        (200, page(&["two"], true, "three")),
        (200, page(&["three"], false, "")),
    ]);
    let client = client_with(transport.clone());
    let mut paginator = client.paginator(list_v2());

    let first = paginator.stream().next().await.unwrap().unwrap();
    assert_eq!(first.contents()[0].key.as_deref(), Some("one"));

    let second = paginator.next_page().await.unwrap();
    assert_eq!(second.contents()[0].key.as_deref(), Some("two"));
    assert!(transport.urls()[1].contains("continuation-token=two"));
}

#[tokio::test]
async fn operation_options_reach_every_page() {
    let transport = Scripted::new(vec![
        (503, String::new()),
        (503, String::new()),
        (503, String::new()),
    ]);
    let client = client_with(transport.clone());

    // The client budget of two attempts is used by default.
    let mut paginator = client.paginator(list_v2());
    assert!(paginator.next_page().await.is_err());
    assert_eq!(transport.urls().len(), 2);

    // Overriding it to one attempt leaves a single request for the page.
    let mut paginator = client.paginator_with_options(
        list_v2(),
        OperationOptions {
            retry_max_attempts: Some(1),
            ..Default::default()
        },
    );
    assert!(paginator.next_page().await.is_err());
    assert_eq!(transport.urls().len(), 3);
}

/// Versioning and uploads page on a key cursor and an opaque id cursor at once.
#[tokio::test]
async fn two_cursor_listings_carry_both_markers() {
    let transport = Scripted::new(vec![
        (
            200,
            "<ListVersionsResult><Name>bucket</Name><IsTruncated>true</IsTruncated>\
             <NextKeyMarker>next-key</NextKeyMarker><NextVersionIdMarker>next-version</NextVersionIdMarker>\
             <Version><Key>one</Key></Version></ListVersionsResult>"
                .to_string(),
        ),
        (
            200,
            "<ListVersionsResult><Name>bucket</Name><IsTruncated>false</IsTruncated></ListVersionsResult>"
                .to_string(),
        ),
        (
            200,
            "<ListMultipartUploadsResult><Bucket>bucket</Bucket><IsTruncated>true</IsTruncated>\
             <NextKeyMarker>upload-key</NextKeyMarker><NextUploadIdMarker>upload-id</NextUploadIdMarker>\
             </ListMultipartUploadsResult>"
                .to_string(),
        ),
        (
            200,
            "<ListMultipartUploadsResult><Bucket>bucket</Bucket><IsTruncated>false</IsTruncated>\
             </ListMultipartUploadsResult>"
                .to_string(),
        ),
    ]);
    let client = client_with(transport.clone());

    let mut versions = client.paginator(ListObjectVersionsRequest {
        bucket: Some("bucket".to_string()),
        ..Default::default()
    });
    while versions.has_next() {
        versions.next_page().await.unwrap();
    }

    let mut uploads = client.paginator(ListMultipartUploadsRequest {
        bucket: Some("bucket".to_string()),
        ..Default::default()
    });
    while uploads.has_next() {
        uploads.next_page().await.unwrap();
    }

    let urls = transport.urls();
    assert_eq!(urls.len(), 4);
    assert!(urls[1].contains("key-marker=next-key"));
    assert!(urls[1].contains("version-id-marker=next-version"));
    assert!(urls[3].contains("key-marker=upload-key"));
    assert!(urls[3].contains("upload-id-marker=upload-id"));
}

#[tokio::test]
async fn list_parts_pages_on_the_part_number() {
    let transport = Scripted::new(vec![
        (
            200,
            "<ListPartsResult><Bucket>bucket</Bucket><IsTruncated>true</IsTruncated>\
             <NextPartNumberMarker>2</NextPartNumberMarker><Part><PartNumber>1</PartNumber></Part>\
             </ListPartsResult>"
                .to_string(),
        ),
        (
            200,
            "<ListPartsResult><Bucket>bucket</Bucket><IsTruncated>false</IsTruncated>\
             <Part><PartNumber>2</PartNumber></Part></ListPartsResult>"
                .to_string(),
        ),
    ]);
    let client = client_with(transport.clone());
    let mut paginator = client.paginator(ListPartsRequest {
        bucket: Some("bucket".to_string()),
        key: Some("key".to_string()),
        upload_id: Some("upload-1".to_string()),
        ..Default::default()
    });

    let pages = paginator.stream().try_collect::<Vec<_>>().await.unwrap();
    assert_eq!(pages.len(), 2);
    assert!(transport.urls()[1].contains("part-number-marker=2"));
}

#[tokio::test]
async fn list_buckets_pages_on_the_marker() {
    let transport = Scripted::new(vec![
        (
            200,
            "<ListAllMyBucketsResult><Buckets><Bucket><Name>b1</Name></Bucket></Buckets>\
             <IsTruncated>true</IsTruncated><NextMarker>b2</NextMarker></ListAllMyBucketsResult>"
                .to_string(),
        ),
        (
            200,
            "<ListAllMyBucketsResult><Buckets><Bucket><Name>b2</Name></Bucket></Buckets>\
             <IsTruncated>false</IsTruncated></ListAllMyBucketsResult>"
                .to_string(),
        ),
    ]);
    let client = client_with(transport.clone());
    let mut paginator = client.paginator(ListBucketsRequest {
        max_keys: Some(1),
        ..Default::default()
    });

    let pages = paginator.stream().try_collect::<Vec<_>>().await.unwrap();
    let names: Vec<String> = pages
        .iter()
        .flat_map(|page| page.buckets().iter().filter_map(|b| b.name.clone()))
        .collect();
    assert_eq!(names, vec!["b1", "b2"]);
    assert!(transport.urls()[1].contains("marker=b2"));
}
