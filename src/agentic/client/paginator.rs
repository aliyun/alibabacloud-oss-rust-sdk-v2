//! Agentic pagination: the list requests that can be walked page by page, and the
//! `AgenticBucketClient::paginator` entry point.
//!
//! A request says how it turns into a paginator, and nothing else; the walks themselves are
//! [`ListAgenticBucketsPaginator`](crate::agentic::ListAgenticBucketsPaginator) and
//! [`ListBucketSpacesPaginator`](crate::agentic::ListBucketSpacesPaginator), which is where the
//! pages are sent and the cursors moved.

use crate::OperationOptions;
use crate::agentic::AgenticBucketClient;
use crate::agentic::models::{ListAgenticBucketsRequest, ListBucketSpacesRequest};
use crate::agentic::paginator::{ListAgenticBucketsPaginator, ListBucketSpacesPaginator};

/// A request that [`AgenticBucketClient::paginator`](AgenticBucketClient::paginator) turns
/// into a paginator.
///
/// The trait is sealed: the supported set is the agentic list operations of this crate,
/// and nothing outside the crate can add to it.
pub trait Paginable: private::Sealed {
    /// The paginator that walks the pages of this request.
    type Paginator<'a>: crate::paginator::Paginator;

    /// Moves the request into a paginator that sends its pages through `client`, with
    /// `options`.
    fn into_paginator<'a>(
        self,
        client: &'a AgenticBucketClient,
        options: OperationOptions,
    ) -> Self::Paginator<'a>;
}

mod private {
    pub trait Sealed {}
}

impl private::Sealed for ListAgenticBucketsRequest {}

impl Paginable for ListAgenticBucketsRequest {
    type Paginator<'a> = ListAgenticBucketsPaginator<'a>;

    fn into_paginator<'a>(
        self,
        client: &'a AgenticBucketClient,
        options: OperationOptions,
    ) -> Self::Paginator<'a> {
        ListAgenticBucketsPaginator::new(client, self, options)
    }
}

impl private::Sealed for ListBucketSpacesRequest {}

impl Paginable for ListBucketSpacesRequest {
    type Paginator<'a> = ListBucketSpacesPaginator<'a>;

    fn into_paginator<'a>(
        self,
        client: &'a AgenticBucketClient,
        options: OperationOptions,
    ) -> Self::Paginator<'a> {
        ListBucketSpacesPaginator::new(client, self, options)
    }
}

impl AgenticBucketClient {
    /// Creates the paginator of an agentic list operation, which walks every page of
    /// `request`.
    ///
    /// The request is moved into the paginator, and the paginator carries its
    /// `continuation_token` from one page to the next: read the pages through
    /// [`has_next`](crate::paginator::Paginator::has_next) and
    /// [`next_page`](crate::paginator::Paginator::next_page), or take them all as a
    /// [`stream`](crate::paginator::Paginator::stream). See the
    /// [module documentation](crate::paginator) for how the walk behaves around the end of a
    /// listing and around a failed page.
    ///
    /// The page size stays the caller's: set `max_keys` on the request to ask for smaller
    /// pages.
    ///
    /// # Arguments
    ///
    /// * `request` - A list request of a type that implements [`Paginable`], describing the
    ///   first page.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use alibabacloud_oss_sdk_rust_v2::agentic::{AgenticBucketClient, ListAgenticBucketsRequest};
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// # use alibabacloud_oss_sdk_rust_v2::paginator::Paginator;
    /// #
    /// # tokio_test::block_on(async {
    /// let config = Config::new()
    ///     .with_region("cn-hangzhou")
    ///     .with_account_id("1234567890123456");
    /// let client = AgenticBucketClient::new(&config).unwrap();
    ///
    /// let mut paginator = client.paginator(ListAgenticBucketsRequest {
    ///     max_keys: Some(50),
    ///     ..Default::default()
    /// });
    ///
    /// while paginator.has_next() {
    ///     match paginator.next_page().await {
    ///         Ok(page) => {
    ///             for bucket in page.agentic_buckets() {
    ///                 println!("{:?}", bucket.name);
    ///             }
    ///         }
    ///         Err(error) => {
    ///             eprintln!("page read failed: {error}");
    ///             break;
    ///         }
    ///     }
    /// }
    /// # })
    /// ```
    ///
    /// The same listing of the bucket spaces of one agentic bucket, taken as a stream:
    ///
    /// ```no_run
    /// # use alibabacloud_oss_sdk_rust_v2::agentic::{AgenticBucketClient, ListBucketSpacesRequest};
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// # use alibabacloud_oss_sdk_rust_v2::paginator::Paginator;
    /// # use futures_util::StreamExt;
    /// #
    /// # tokio_test::block_on(async {
    /// let config = Config::new()
    ///     .with_region("cn-hangzhou")
    ///     .with_account_id("1234567890123456");
    /// let client = AgenticBucketClient::new(&config).unwrap();
    ///
    /// let mut paginator = client.paginator(ListBucketSpacesRequest {
    ///     bucket: Some("example-agentic".to_string()),
    ///     ..Default::default()
    /// });
    ///
    /// let mut stream = paginator.stream();
    /// while let Some(item) = stream.next().await {
    ///     match item {
    ///         Ok(page) => println!("{}", page.bucket_spaces().len()),
    ///         Err(error) => eprintln!("page read failed: {error}"),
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

    /// Creates the paginator of an agentic list operation, overriding the per-operation
    /// options that every page is sent with.
    ///
    /// This is the paginator form of the `<operation>_with_options` methods: the options
    /// select the retry budget and the attempt timeout of each page request, not of the walk
    /// as a whole. A page that needs a longer budget is one page of the same listing.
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
    /// # use alibabacloud_oss_sdk_rust_v2::agentic::{AgenticBucketClient, ListBucketSpacesRequest};
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// # use alibabacloud_oss_sdk_rust_v2::paginator::Paginator;
    /// # use alibabacloud_oss_sdk_rust_v2::OperationOptions;
    /// #
    /// # tokio_test::block_on(async {
    /// let config = Config::new()
    ///     .with_region("cn-hangzhou")
    ///     .with_account_id("1234567890123456");
    /// let client = AgenticBucketClient::new(&config).unwrap();
    ///
    /// let mut paginator = client.paginator_with_options(
    ///     ListBucketSpacesRequest {
    ///         bucket: Some("example-agentic".to_string()),
    ///         max_keys: Some(50),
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
    ///     println!("{}", page.bucket_spaces().len());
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
