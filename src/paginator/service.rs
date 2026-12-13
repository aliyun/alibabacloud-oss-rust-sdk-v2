//! The paginator of the service list operation.

use std::future::Future;

use crate::OperationOptions;
use crate::client::Client;
use crate::models::{ListBucketsRequest, ListBucketsResult};
use crate::paginator::{Paginator, Walk, no_more_pages};

/// Iterates over the pages of a [`ListBucketsRequest`].
///
/// Built by [`Client::paginator`](Client::paginator). The `marker` of the request is
/// updated from the `NextMarker` of every page.
pub struct ListBucketsPaginator<'a> {
    walk: Walk<'a>,
    request: ListBucketsRequest,
}

impl<'a> ListBucketsPaginator<'a> {
    pub(crate) fn new(
        client: &'a Client,
        request: ListBucketsRequest,
        options: OperationOptions,
    ) -> Self {
        Self {
            walk: Walk::new(client, options),
            request,
        }
    }
}

impl Paginator for ListBucketsPaginator<'_> {
    type Page = ListBucketsResult;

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
                .list_buckets_with_options(&self.request, self.walk.options.clone())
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
