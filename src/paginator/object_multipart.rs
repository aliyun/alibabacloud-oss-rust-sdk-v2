//! The paginators of the multipart list operations.

use std::future::Future;

use crate::OperationOptions;
use crate::client::Client;
use crate::models::{
    ListMultipartUploadsRequest, ListMultipartUploadsResult, ListPartsRequest, ListPartsResult,
};
use crate::paginator::{Paginator, Walk, no_more_pages};

/// Iterates over the pages of a [`ListPartsRequest`].
///
/// Built by [`Client::paginator`](Client::paginator). The `part_number_marker` of the
/// request is updated from the
/// `NextPartNumberMarker` of every page; `bucket`, `key` and `upload_id` stay the same.
pub struct ListPartsPaginator<'a> {
    walk: Walk<'a>,
    request: ListPartsRequest,
}

impl<'a> ListPartsPaginator<'a> {
    pub(crate) fn new(
        client: &'a Client,
        request: ListPartsRequest,
        options: OperationOptions,
    ) -> Self {
        Self {
            walk: Walk::new(client, options),
            request,
        }
    }
}

impl Paginator for ListPartsPaginator<'_> {
    type Page = ListPartsResult;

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
                .list_parts_with_options(&self.request, self.walk.options.clone())
                .await?;
            if page.is_truncated() {
                self.request.part_number_marker = Some(page.next_part_number_marker());
            } else {
                self.walk.finished = true;
            }

            Ok(page)
        }
    }
}

/// Iterates over the pages of a [`ListMultipartUploadsRequest`].
///
/// Built by [`Client::paginator`](Client::paginator). The listing is ordered by key and
/// then by upload id, so
/// `key_marker` and `upload_id_marker` move together.
pub struct ListMultipartUploadsPaginator<'a> {
    walk: Walk<'a>,
    request: ListMultipartUploadsRequest,
}

impl<'a> ListMultipartUploadsPaginator<'a> {
    pub(crate) fn new(
        client: &'a Client,
        request: ListMultipartUploadsRequest,
        options: OperationOptions,
    ) -> Self {
        Self {
            walk: Walk::new(client, options),
            request,
        }
    }
}

impl Paginator for ListMultipartUploadsPaginator<'_> {
    type Page = ListMultipartUploadsResult;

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
                .list_multipart_uploads_with_options(&self.request, self.walk.options.clone())
                .await?;
            if page.is_truncated() {
                self.request.key_marker = Some(page.next_key_marker().to_string());
                self.request.upload_id_marker = Some(page.next_upload_id_marker().to_string());
            } else {
                self.walk.finished = true;
            }

            Ok(page)
        }
    }
}
