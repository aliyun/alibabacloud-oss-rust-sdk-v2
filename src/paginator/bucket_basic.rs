//! The paginators of the bucket list operations.

use std::future::Future;

use crate::OperationOptions;
use crate::client::Client;
use crate::models::{
    ListObjectsRequest, ListObjectsResult, ListObjectsV2Request, ListObjectsV2Result,
};
use crate::paginator::{Paginator, Walk, no_more_pages};

/// Iterates over the pages of a [`ListObjectsRequest`].
///
/// Built by [`Client::paginator`](Client::paginator). The `marker` of the request is
/// updated from the `NextMarker` of every page.
pub struct ListObjectsPaginator<'a> {
    walk: Walk<'a>,
    request: ListObjectsRequest,
}

impl<'a> ListObjectsPaginator<'a> {
    pub(crate) fn new(
        client: &'a Client,
        request: ListObjectsRequest,
        options: OperationOptions,
    ) -> Self {
        Self {
            walk: Walk::new(client, options),
            request,
        }
    }
}

impl Paginator for ListObjectsPaginator<'_> {
    type Page = ListObjectsResult;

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
                .list_objects_with_options(&self.request, self.walk.options.clone())
                .await?;
            if page.is_truncated() {
                self.request.marker = Some(page.next_marker().to_string());
            } else {
                self.walk.finished = true;
            }

            Ok(page)
        }
    }
}

/// Iterates over the pages of a [`ListObjectsV2Request`].
///
/// Built by [`Client::paginator`](Client::paginator). The `continuation_token` of the
/// request is updated from the `NextContinuationToken` of every page.
pub struct ListObjectsV2Paginator<'a> {
    walk: Walk<'a>,
    request: ListObjectsV2Request,
}

impl<'a> ListObjectsV2Paginator<'a> {
    pub(crate) fn new(
        client: &'a Client,
        request: ListObjectsV2Request,
        options: OperationOptions,
    ) -> Self {
        Self {
            walk: Walk::new(client, options),
            request,
        }
    }
}

impl Paginator for ListObjectsV2Paginator<'_> {
    type Page = ListObjectsV2Result;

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
                .list_objects_v2_with_options(&self.request, self.walk.options.clone())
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
