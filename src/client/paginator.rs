//! Pagination: the requests that can be walked page by page, and the
//! `Client::paginator` entry point.
//!
//! A request says how it turns into a paginator, and nothing else; the walks themselves are
//! the `XxxPaginator` types of the [`paginator`](crate::paginator) module, which is where
//! the pages are sent and the cursors moved.

use crate::OperationOptions;
use crate::client::Client;
use crate::models::{
    ListBucketsRequest, ListMultipartUploadsRequest, ListObjectVersionsRequest, ListObjectsRequest,
    ListObjectsV2Request, ListPartsRequest,
};
use crate::paginator::{
    ListBucketsPaginator, ListMultipartUploadsPaginator, ListObjectVersionsPaginator,
    ListObjectsPaginator, ListObjectsV2Paginator, ListPartsPaginator,
};

/// A request that [`Client::paginator`](Client::paginator) turns into a paginator.
///
/// The trait is sealed, so the supported set is the list operations this crate implements
/// and cannot be extended outside the crate.
pub trait Paginable: private::Sealed {
    /// The paginator that walks the pages of this request.
    type Paginator<'a>: crate::paginator::Paginator;

    /// Moves the request into a paginator that sends its pages through `client`, with
    /// `options`.
    fn into_paginator<'a>(
        self,
        client: &'a Client,
        options: OperationOptions,
    ) -> Self::Paginator<'a>;
}

mod private {
    pub trait Sealed {}
}

impl private::Sealed for ListObjectsRequest {}

impl Paginable for ListObjectsRequest {
    type Paginator<'a> = ListObjectsPaginator<'a>;

    fn into_paginator<'a>(
        self,
        client: &'a Client,
        options: OperationOptions,
    ) -> Self::Paginator<'a> {
        ListObjectsPaginator::new(client, self, options)
    }
}

impl private::Sealed for ListObjectsV2Request {}

impl Paginable for ListObjectsV2Request {
    type Paginator<'a> = ListObjectsV2Paginator<'a>;

    fn into_paginator<'a>(
        self,
        client: &'a Client,
        options: OperationOptions,
    ) -> Self::Paginator<'a> {
        ListObjectsV2Paginator::new(client, self, options)
    }
}

impl private::Sealed for ListObjectVersionsRequest {}

impl Paginable for ListObjectVersionsRequest {
    type Paginator<'a> = ListObjectVersionsPaginator<'a>;

    fn into_paginator<'a>(
        self,
        client: &'a Client,
        options: OperationOptions,
    ) -> Self::Paginator<'a> {
        ListObjectVersionsPaginator::new(client, self, options)
    }
}

impl private::Sealed for ListPartsRequest {}

impl Paginable for ListPartsRequest {
    type Paginator<'a> = ListPartsPaginator<'a>;

    fn into_paginator<'a>(
        self,
        client: &'a Client,
        options: OperationOptions,
    ) -> Self::Paginator<'a> {
        ListPartsPaginator::new(client, self, options)
    }
}

impl private::Sealed for ListMultipartUploadsRequest {}

impl Paginable for ListMultipartUploadsRequest {
    type Paginator<'a> = ListMultipartUploadsPaginator<'a>;

    fn into_paginator<'a>(
        self,
        client: &'a Client,
        options: OperationOptions,
    ) -> Self::Paginator<'a> {
        ListMultipartUploadsPaginator::new(client, self, options)
    }
}

impl private::Sealed for ListBucketsRequest {}

impl Paginable for ListBucketsRequest {
    type Paginator<'a> = ListBucketsPaginator<'a>;

    fn into_paginator<'a>(
        self,
        client: &'a Client,
        options: OperationOptions,
    ) -> Self::Paginator<'a> {
        ListBucketsPaginator::new(client, self, options)
    }
}

impl Client {
    /// Creates the paginator of a list operation, which walks every page of `request`.
    ///
    /// The request is moved into the paginator, and the paginator carries its page cursor
    /// from one page to the next: read the pages through
    /// [`has_next`](crate::paginator::Paginator::has_next) and
    /// [`next_page`](crate::paginator::Paginator::next_page), or take them all as a
    /// [`stream`](crate::paginator::Paginator::stream). See the
    /// [module documentation](crate::paginator) for how the walk behaves around the end of a
    /// listing and around a failed page.
    ///
    /// The page size stays the caller's: set `max_keys`, `max_parts` or `max_uploads` on the
    /// request to ask for smaller pages.
    ///
    /// # Arguments
    ///
    /// * `request` - A list request of a type that implements [`Paginable`], describing the
    ///   first page.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use alibabacloud_oss_sdk_rust_v2::client::Client;
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// # use alibabacloud_oss_sdk_rust_v2::models::ListObjectsV2Request;
    /// # use alibabacloud_oss_sdk_rust_v2::paginator::Paginator;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let mut paginator = client.paginator(ListObjectsV2Request {
    ///     bucket: Some("my-bucket".to_string()),
    ///     ..Default::default()
    /// });
    ///
    /// while paginator.has_next() {
    ///     match paginator.next_page().await {
    ///         Ok(page) => {
    ///             for object in page.contents() {
    ///                 println!("{:?} {:?}", object.key, object.size);
    ///             }
    ///         }
    ///         // A page that failed was not consumed: the cursor stayed where it was, so
    ///         // the walk still sits on it. Breaking out here just leaves it unread.
    ///         Err(e) => {
    ///             eprintln!("page read failed: {e}");
    ///             break;
    ///         }
    ///     }
    /// }
    /// # })
    /// ```
    ///
    /// The same listing, taken as a stream. A page that fails arrives as an `Err` item and
    /// ends the stream, so the error is reported rather than swallowed:
    ///
    /// ```no_run
    /// # use alibabacloud_oss_sdk_rust_v2::client::Client;
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// # use alibabacloud_oss_sdk_rust_v2::models::ListObjectsV2Request;
    /// # use alibabacloud_oss_sdk_rust_v2::paginator::Paginator;
    /// # use futures_util::StreamExt;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let mut paginator = client.paginator(ListObjectsV2Request {
    ///     bucket: Some("my-bucket".to_string()),
    ///     ..Default::default()
    /// });
    ///
    /// let mut stream = paginator.stream();
    /// while let Some(item) = stream.next().await {
    ///     match item {
    ///         Ok(page) => {
    ///             for object in page.contents() {
    ///                 println!("{:?}", object.key);
    ///             }
    ///         }
    ///         Err(e) => eprintln!("page read failed: {e}"),
    ///     }
    /// }
    /// # })
    /// ```
    pub fn paginator<R>(&self, request: R) -> R::Paginator<'_>
    where
        R: Paginable,
    {
        self.paginator_with_options(request, OperationOptions::default())
    }

    /// Creates the paginator of a list operation, overriding the per-operation options that
    /// every page is sent with.
    ///
    /// This is the paginator form of the `<operation>_with_options` methods: the options
    /// select the retry budget and the attempt timeout of each page request, not of the walk
    /// as a whole, so a page that needs a longer budget is still one page of the same
    /// listing.
    ///
    /// # Arguments
    ///
    /// * `request` - A list request of a type that implements [`Paginable`], describing the
    ///   first page.
    /// * `options` - The per-operation options every page is sent with.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use alibabacloud_oss_sdk_rust_v2::client::Client;
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// # use alibabacloud_oss_sdk_rust_v2::models::ListObjectsV2Request;
    /// # use alibabacloud_oss_sdk_rust_v2::paginator::Paginator;
    /// # use alibabacloud_oss_sdk_rust_v2::OperationOptions;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let mut paginator = client.paginator_with_options(
    ///     ListObjectsV2Request {
    ///         bucket: Some("my-bucket".to_string()),
    ///         ..Default::default()
    ///     },
    ///     OperationOptions {
    ///         retry_max_attempts: Some(1),
    ///         ..Default::default()
    ///     },
    /// );
    ///
    /// while paginator.has_next() {
    ///     let page = paginator.next_page().await.unwrap();
    ///     println!("{}", page.contents().len());
    /// }
    /// # })
    /// ```
    pub fn paginator_with_options<R>(
        &self,
        request: R,
        options: OperationOptions,
    ) -> R::Paginator<'_>
    where
        R: Paginable,
    {
        request.into_paginator(self, options)
    }
}
