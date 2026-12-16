//! Paginators: the `XxxPaginator` type of each list operation, and the [`Paginator`]
//! interface they all share.
//!
//! A paginator is created from the client facade — `client.paginator(request)` — and owns its
//! request, so it can carry the page cursor between calls without the caller touching it.
//! Which requests can be paginated is decided by
//! [`Paginable`](crate::client::Paginable), in the client layer the way
//! [`Presignable`](crate::client::Presignable) is; this module holds the walks. The agentic
//! listings are decided by [`Paginable`](crate::agentic::Paginable) and walked by the
//! paginators of [`agentic`](crate::agentic). Two ways to drive one:
//!
//! - [`has_next`](Paginator::has_next) as the loop condition and
//!   [`next_page`](Paginator::next_page) as the body, which is the shape the Go and Java
//!   SDKs use. Because the end of the listing is expressed by the condition, the one value
//!   `next_page` returns is a page and the one error channel is yours:
//!
//!   ```no_run
//!   # use alibabacloud_oss_sdk_rust_v2::client::Client;
//!   # use alibabacloud_oss_sdk_rust_v2::config::Config;
//!   # use alibabacloud_oss_sdk_rust_v2::models::ListObjectsV2Request;
//!   # use alibabacloud_oss_sdk_rust_v2::paginator::Paginator;
//!   #
//!   # tokio_test::block_on(async {
//!   let client = Client::new(&Config::default()).unwrap();
//!   let mut paginator = client.paginator(ListObjectsV2Request {
//!       bucket: Some("my-bucket".to_string()),
//!       ..Default::default()
//!   });
//!
//!   while paginator.has_next() {
//!       match paginator.next_page().await {
//!           Ok(page) => {
//!               for object in page.contents() {
//!                   println!("{:?}", object.key);
//!               }
//!           }
//!           Err(e) => {
//!               eprintln!("page read failed: {e}");
//!               break;
//!           }
//!       }
//!   }
//!   # })
//!   ```
//! - [`stream`](Paginator::stream) exposes the same pages as a
//!   [`futures_util::stream::Stream`] for the combinator style
//!   (`try_for_each`, `try_take_while`, `try_collect`).
//!
//! Both stop on `IsTruncated` false, which is what the service reports; a page that
//! comes back with an empty cursor but a truncated flag still asks for a follow-up.
//!
//! An error never consumes a page: `next_page` reports it unchanged and leaves the cursor
//! where it was, so `has_next` is still true and the next call asks for that page again.
//! Calling `next_page` once the listing has ended reports a `ClientError` coded
//! `NoMorePages` rather than sending a request, which is what the condition is there for.
//!
//! A stream is the one place where an error is terminal: it yields the failed page as
//! `Err` and ends, so a consumer cannot spin on a page that keeps failing. The paginator
//! itself is untouched, so the walk continues from that page — through `next_page()` or a
//! fresh stream. And because a stream is iterator-shaped, one built on a listing that has
//! already ended yields nothing instead of reporting `NoMorePages`.
//!
//! A paginator never changes the page size of the request it was given — set
//! `max_keys`/`max_parts`/`max_uploads` on the request if you want smaller pages.
//!
//! [`next_page`](Paginator::next_page) is the one method an operation writes, because it is
//! the one thing that differs there: which operation to call, and which fields carry the
//! cursor. [`has_next`](Paginator::has_next) reads the shared end-of-listing flag, and
//! [`stream`](Paginator::stream) is built on the two, so both come from the trait.

mod bucket_basic;
mod bucket_versioning;
mod object_multipart;
mod service;

use std::future::Future;

use futures_util::{Stream, StreamExt};

use crate::client::Client;
use crate::{ClientError, OperationOptions};

pub use self::bucket_basic::*;
pub use self::bucket_versioning::*;
pub use self::object_multipart::*;
pub use self::service::*;

/// Iterates over the pages of a list operation.
///
/// Implemented by one type per operation — [`ListObjectsV2Paginator`],
/// [`ListPartsPaginator`], and so on — each of which is built by
/// [`Client::paginator`](crate::client::Client::paginator) from the matching request. Code
/// that only needs to walk a listing can be generic over this trait.
pub trait Paginator {
    /// The result type of one page of the listing.
    type Page: Send;

    /// Whether there is a page left to read.
    ///
    /// It stays true across a failed page, because the cursor of a page that never came
    /// back was never confirmed.
    fn has_next(&self) -> bool;

    /// Reads the next page of the listing.
    ///
    /// Call it while [`has_next`](Self::has_next) is true. Once the listing has ended it
    /// reports a `ClientError` whose code is `NoMorePages`; a page that fails is reported
    /// unchanged and leaves the cursor where it was, so the next call asks for that page
    /// again.
    ///
    /// The `+ Send` bound on the returned future is part of the interface, which is why it
    /// is spelled as `impl Future` rather than as an `async fn`.
    fn next_page(
        &mut self,
    ) -> impl Future<Output = Result<Self::Page, Box<dyn std::error::Error + Send + Sync>>> + Send
    where
        Self: Send;

    /// The remaining pages as a stream of results.
    ///
    /// The stream borrows the paginator, so an early `break` hands it back, and it is
    /// `Unpin`, so the combinators need no pinning. Items are `Result`s, so drive it with
    /// the `try_*` combinators. A stream ends after the last page or after a failed page;
    /// building another one resumes at the page that failed, and past the end of the
    /// listing it yields nothing without sending a request.
    fn stream(
        &mut self,
    ) -> impl Stream<Item = Result<Self::Page, Box<dyn std::error::Error + Send + Sync>>>
    + Send
    + Unpin
    + '_
    where
        Self: Send,
    {
        futures_util::stream::unfold((self, false), |(state, ended)| async move {
            if ended || !state.has_next() {
                return None;
            }
            let page = state.next_page().await;
            let stop = page.is_err();
            Some((page, (state, stop)))
        })
        .boxed()
    }
}

/// The part of a paginator that every operation needs in the same way: the client that
/// sends the pages, the options they are sent with, and whether the listing has ended.
///
/// The client type is a parameter: the agentic listings are walked through
/// [`AgenticBucketClient`](crate::agentic::AgenticBucketClient), which owns a client.
pub(crate) struct Walk<'a, C = Client> {
    pub(crate) client: &'a C,
    pub(crate) options: OperationOptions,
    pub(crate) finished: bool,
}

impl<'a, C> Walk<'a, C> {
    pub(crate) fn new(client: &'a C, options: OperationOptions) -> Self {
        Self {
            client,
            options,
            finished: false,
        }
    }
}

/// The error a paginator reports instead of sending a request past the end of a listing.
pub(crate) fn no_more_pages() -> Box<dyn std::error::Error + Send + Sync> {
    Box::new(ClientError::new(
        "NoMorePages",
        "the listing has no more pages",
    ))
}
