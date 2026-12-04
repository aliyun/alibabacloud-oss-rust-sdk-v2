//! Body stream types and the BodyDataReader trait.

use bytes::Bytes;
use futures_util::Stream;
use futures_util::StreamExt;
use log::error;
use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll};

/// A boxed stream of body chunks. `Send` but not `Sync`: poll it from one
/// task at a time (`poll_next` requires `&mut self`).
pub struct ByteStream(
    Pin<Box<dyn Stream<Item = Result<Bytes, Box<dyn std::error::Error + Send + Sync>>> + Send>>,
);

impl Stream for ByteStream {
    type Item = Result<Bytes, Box<dyn std::error::Error + Send + Sync>>;

    fn poll_next(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        self.0.as_mut().poll_next(cx)
    }
}

impl ByteStream {
    pub fn new<S>(stream: S) -> Self
    where
        S: Stream<Item = Result<Bytes, Box<dyn std::error::Error + Send + Sync>>> + Send + 'static,
    {
        Self(Box::pin(stream))
    }
}

/// The response body stream carried by operation outputs and result models.
pub type BodyStream =
    Pin<Box<dyn Stream<Item = Result<Bytes, Box<dyn std::error::Error + Send + Sync>>> + Send>>;

/// Reads data from a result that carries a body stream.
pub trait BodyDataReader {
    /// Reads all remaining data from the body stream and returns the bytes.
    fn get_all_data(
        &mut self,
    ) -> impl Future<Output = Result<Vec<u8>, Box<dyn std::error::Error + Send + Sync>>> + Send
    where
        Self: Send,
    {
        async move {
            if let Some(mut body_stream) = self.take_body() {
                let mut full_data = Vec::new();
                while let Some(chunk_result) = body_stream.next().await {
                    match chunk_result {
                        Ok(chunk) => full_data.extend_from_slice(&chunk),
                        Err(e) => {
                            error!("Error reading body chunk: {}", e);
                            return Err(e);
                        }
                    }
                }
                Ok(full_data)
            } else {
                // No body: return empty bytes.
                Ok(Vec::new())
            }
        }
    }

    /// Takes the body stream, if any.
    fn take_body(&mut self) -> Option<BodyStream>;

    /// Sets the body stream.
    fn set_body(&mut self, body: Option<BodyStream>);

    /// Reads the next chunk from the body stream, keeping the stream available
    /// for subsequent calls. Returns `Ok(None)` at end of stream.
    fn try_next(
        &mut self,
    ) -> impl Future<Output = Result<Option<Bytes>, Box<dyn std::error::Error + Send + Sync>>> + Send
    where
        Self: Send,
    {
        async move {
            if let Some(mut body_stream) = self.take_body() {
                let result = body_stream.next().await;
                self.set_body(Some(body_stream));
                match result {
                    Some(Ok(bytes)) => Ok(Some(bytes)),
                    Some(Err(e)) => Err(e),
                    None => Ok(None),
                }
            } else {
                Ok(None)
            }
        }
    }
}
