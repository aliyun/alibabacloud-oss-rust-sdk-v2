use async_trait::async_trait;
use futures_util::TryStreamExt;
use http::StatusCode;

use super::{ExecuteContext, ExecuteMiddleware};
use crate::transport::{RequestMessage, ResponseBody, ResponseMessage};
use crate::utils::header_map_to_hash_map;

/// The terminal middleware that sends the request over HTTP.
///
/// Error responses (non-2xx) and 203 responses are buffered into memory;
/// successful responses are streamed.
pub struct TransportExecuteMiddleware {
    http_client: reqwest::Client,
}

impl TransportExecuteMiddleware {
    pub fn new(http_client: reqwest::Client) -> Self {
        Self { http_client }
    }
}

#[async_trait]
impl ExecuteMiddleware for TransportExecuteMiddleware {
    async fn execute(
        &self,
        request: &mut RequestMessage,
        context: &mut ExecuteContext,
    ) -> Result<ResponseMessage, Box<dyn std::error::Error + Send + Sync>> {
        // Replayable bodies are cloned so the original stays available for
        // retries; non-replayable bodies are consumed.
        let body_to_send = match &request.body {
            Some(body) if body.is_replayable() => body.try_clone(),
            Some(_) => request.body.take(),
            None => None,
        };

        let mut builder = self
            .http_client
            .request(request.method.clone(), request.uri.as_str());
        for (name, value) in &request.headers {
            builder = builder.header(name, value);
        }
        if let Some(timeout) = context.request_once_timeout {
            builder = builder.timeout(timeout);
        }
        if let Some(content) = body_to_send {
            builder = builder.body(content.into_reqwest_body().await?);
        }

        let response = builder.send().await?;
        let status = response.status();
        let headers = header_map_to_hash_map(response.headers());
        let request_target = request.request_target();

        let body = if !status.is_success() || status == StatusCode::NON_AUTHORITATIVE_INFORMATION {
            ResponseBody::Buffered(response.bytes().await?)
        } else {
            ResponseBody::Stream(Box::pin(
                response
                    .bytes_stream()
                    .map_err(|e| Box::new(e) as Box<dyn std::error::Error + Send + Sync>),
            ))
        };

        Ok(ResponseMessage {
            status,
            headers,
            body,
            request_target,
        })
    }
}
