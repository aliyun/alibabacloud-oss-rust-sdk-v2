//! The paginator of the versioned list operation.

use std::future::Future;

use crate::OperationOptions;
use crate::client::Client;
use crate::models::{ListObjectVersionsRequest, ListObjectVersionsResult};
use crate::paginator::{Paginator, Walk, no_more_pages};

/// Iterates over the pages of a [`ListObjectVersionsRequest`].
///
/// Built by [`Client::paginator`](Client::paginator). The listing is ordered by key and
/// then by version, so
/// `key_marker` and `version_id_marker` move together.
pub struct ListObjectVersionsPaginator<'a> {
    walk: Walk<'a>,
    request: ListObjectVersionsRequest,
}

impl<'a> ListObjectVersionsPaginator<'a> {
    pub(crate) fn new(
        client: &'a Client,
        request: ListObjectVersionsRequest,
        options: OperationOptions,
    ) -> Self {
        Self {
            walk: Walk::new(client, options),
            request,
        }
    }
}

impl Paginator for ListObjectVersionsPaginator<'_> {
    type Page = ListObjectVersionsResult;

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
                .list_object_versions_with_options(&self.request, self.walk.options.clone())
                .await?;
            if page.is_truncated() {
                self.request.key_marker = Some(page.next_key_marker().to_string());
                self.request.version_id_marker = Some(page.next_version_id_marker().to_string());
            } else {
                self.walk.finished = true;
            }

            Ok(page)
        }
    }
}
