//! Paginators of the agentic listings: the walk of a
//! [`ListAgenticBucketsRequest`] and of a [`ListBucketSpacesRequest`].
//!
//! Both listings carry the cursor in `continuation-token`, which the request sends and the
//! page returns as `NextContinuationToken`, and both stop on the page that says it is not
//! truncated. They are built by [`AgenticBucketClient::paginator`](super::AgenticBucketClient::paginator)
//! and driven through the shared [`Paginator`] trait: `has_next`/`next_page` and `stream`
//! behave as they do for the listings of a plain client.

use std::future::Future;

use crate::OperationOptions;
use crate::agentic::models::{
    ListAgenticBucketsRequest, ListAgenticBucketsResult, ListBucketSpacesRequest,
    ListBucketSpacesResult,
};
use crate::paginator::{Paginator, Walk, no_more_pages};

use super::AgenticBucketClient;

/// Iterates over the pages of a [`ListAgenticBucketsRequest`].
///
/// Built by [`AgenticBucketClient::paginator`](super::AgenticBucketClient::paginator) from a
/// request this crate makes [`Paginable`](super::Paginable). The `continuation_token` of the
/// request is updated from the `NextContinuationToken` of every page.
pub struct ListAgenticBucketsPaginator<'a> {
    walk: Walk<'a, AgenticBucketClient>,
    request: ListAgenticBucketsRequest,
}

impl<'a> ListAgenticBucketsPaginator<'a> {
    pub(crate) fn new(
        client: &'a AgenticBucketClient,
        request: ListAgenticBucketsRequest,
        options: OperationOptions,
    ) -> Self {
        Self {
            walk: Walk::new(client, options),
            request,
        }
    }
}

impl Paginator for ListAgenticBucketsPaginator<'_> {
    type Page = ListAgenticBucketsResult;

    fn has_next(&self) -> bool {
        !self.walk.finished
    }

    #[allow(clippy::manual_async_fn)]
    fn next_page(
        &mut self,
    ) -> impl Future<Output = Result<Self::Page, Box<dyn std::error::Error + Send + Sync>>> + Send
    {
        async move {
            if self.walk.finished {
                return Err(no_more_pages());
            }
            let page = self
                .walk
                .client
                .list_agentic_buckets_with_options(&self.request, self.walk.options.clone())
                .await?;
            if page.is_truncated() {
                self.request.continuation_token = Some(page.next_continuation_token().to_string());
            } else {
                self.walk.finished = true;
            }

            Ok(page)
        }
    }
}

/// Iterates over the pages of a [`ListBucketSpacesRequest`].
///
/// Built by [`AgenticBucketClient::paginator`](super::AgenticBucketClient::paginator) from a
/// request this crate makes [`Paginable`](super::Paginable). The `continuation_token` of the
/// request is updated from the `NextContinuationToken` of every page; `prefix`, `start_after`
/// and the page size stay as the caller set them.
pub struct ListBucketSpacesPaginator<'a> {
    walk: Walk<'a, AgenticBucketClient>,
    request: ListBucketSpacesRequest,
}

impl<'a> ListBucketSpacesPaginator<'a> {
    pub(crate) fn new(
        client: &'a AgenticBucketClient,
        request: ListBucketSpacesRequest,
        options: OperationOptions,
    ) -> Self {
        Self {
            walk: Walk::new(client, options),
            request,
        }
    }
}

impl Paginator for ListBucketSpacesPaginator<'_> {
    type Page = ListBucketSpacesResult;

    fn has_next(&self) -> bool {
        !self.walk.finished
    }

    #[allow(clippy::manual_async_fn)]
    fn next_page(
        &mut self,
    ) -> impl Future<Output = Result<Self::Page, Box<dyn std::error::Error + Send + Sync>>> + Send
    {
        async move {
            if self.walk.finished {
                return Err(no_more_pages());
            }
            let page = self
                .walk
                .client
                .list_bucket_spaces_with_options(&self.request, self.walk.options.clone())
                .await?;
            if page.is_truncated() {
                self.request.continuation_token = Some(page.next_continuation_token().to_string());
            } else {
                self.walk.finished = true;
            }

            Ok(page)
        }
    }
}
