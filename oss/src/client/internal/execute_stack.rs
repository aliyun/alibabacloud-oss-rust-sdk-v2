use std::sync::{Arc, Mutex};

use super::{ExecuteContext, ExecuteMiddleware};
use crate::transport::{RequestMessage, ResponseMessage};

/// A factory that wraps the next middleware into a new one.
pub type MiddlewareFactory =
    Arc<dyn Fn(Arc<dyn ExecuteMiddleware>) -> Arc<dyn ExecuteMiddleware> + Send + Sync>;

/// The executor stack: a terminal transport middleware plus a list of
/// middleware factories.
///
/// Factories are pushed in outer-to-inner order; `resolve` folds them from
/// the last pushed to the first, wrapping the transport, and caches the
/// resulting chain. Pushing a new factory invalidates the cache.
pub struct ExecuteStack {
    transport: Arc<dyn ExecuteMiddleware>,
    stack: Vec<(MiddlewareFactory, &'static str)>,
    cached: Mutex<Option<Arc<dyn ExecuteMiddleware>>>,
}

impl ExecuteStack {
    pub fn new(transport: Arc<dyn ExecuteMiddleware>) -> Self {
        Self {
            transport,
            stack: Vec::new(),
            cached: Mutex::new(None),
        }
    }

    /// Pushes a middleware factory onto the stack. The first pushed factory
    /// becomes the outermost middleware.
    pub fn push(&mut self, create: MiddlewareFactory, name: &'static str) {
        self.stack.push((create, name));
        *self.cached.lock().unwrap() = None;
    }

    /// Resolves (and caches) the middleware chain.
    pub fn resolve(&self) -> Arc<dyn ExecuteMiddleware> {
        let mut cached = self.cached.lock().unwrap();
        if let Some(cached) = cached.as_ref() {
            return cached.clone();
        }

        let mut inner = self.transport.clone();
        for (create, _name) in self.stack.iter().rev() {
            inner = create(inner);
        }

        *cached = Some(inner.clone());
        inner
    }

    /// Executes the request through the resolved middleware chain.
    pub async fn execute(
        &self,
        request: &mut RequestMessage,
        context: &mut ExecuteContext,
    ) -> Result<ResponseMessage, Box<dyn std::error::Error + Send + Sync>> {
        self.resolve().execute(request, context).await
    }
}

#[cfg(test)]
mod tests {
    use async_trait::async_trait;
    use http::{Method, StatusCode};
    use url::Url;

    use super::*;
    use crate::transport::ResponseBody;

    /// Records the order in which middlewares run.
    struct Recorder {
        name: &'static str,
        log: Arc<Mutex<Vec<&'static str>>>,
        next: Option<Arc<dyn ExecuteMiddleware>>,
    }

    #[async_trait]
    impl ExecuteMiddleware for Recorder {
        async fn execute(
            &self,
            request: &mut RequestMessage,
            context: &mut ExecuteContext,
        ) -> Result<ResponseMessage, Box<dyn std::error::Error + Send + Sync>> {
            self.log.lock().unwrap().push(self.name);
            match &self.next {
                Some(next) => next.execute(request, context).await,
                None => Ok(ResponseMessage {
                    status: StatusCode::OK,
                    headers: Default::default(),
                    body: ResponseBody::Buffered(bytes::Bytes::new()),
                    request_target: request.request_target(),
                }),
            }
        }
    }

    fn request() -> RequestMessage {
        RequestMessage::new(Method::GET, Url::parse("https://example.com").unwrap())
    }

    #[tokio::test]
    async fn test_stack_execute_order() {
        let log = Arc::new(Mutex::new(Vec::new()));
        let transport = Arc::new(Recorder {
            name: "Transport",
            log: log.clone(),
            next: None,
        });
        let mut stack = ExecuteStack::new(transport);

        let log_a = log.clone();
        stack.push(
            Arc::new(move |next| {
                Arc::new(Recorder {
                    name: "A",
                    log: log_a.clone(),
                    next: Some(next),
                })
            }),
            "A",
        );
        let log_b = log.clone();
        stack.push(
            Arc::new(move |next| {
                Arc::new(Recorder {
                    name: "B",
                    log: log_b.clone(),
                    next: Some(next),
                })
            }),
            "B",
        );

        let mut context = ExecuteContext::default();
        stack.execute(&mut request(), &mut context).await.unwrap();

        // First pushed (A) is outermost.
        assert_eq!(*log.lock().unwrap(), vec!["A", "B", "Transport"]);
    }

    #[tokio::test]
    async fn test_stack_resolve_cached_and_invalidated() {
        let log = Arc::new(Mutex::new(Vec::new()));
        let transport = Arc::new(Recorder {
            name: "Transport",
            log: log.clone(),
            next: None,
        });
        let mut stack = ExecuteStack::new(transport);

        let first = stack.resolve();
        let second = stack.resolve();
        assert!(Arc::ptr_eq(&first, &second));

        let log_a = log.clone();
        stack.push(
            Arc::new(move |next| {
                Arc::new(Recorder {
                    name: "A",
                    log: log_a.clone(),
                    next: Some(next),
                })
            }),
            "A",
        );
        let third = stack.resolve();
        assert!(!Arc::ptr_eq(&first, &third));

        let mut context = ExecuteContext::default();
        stack.execute(&mut request(), &mut context).await.unwrap();
        assert_eq!(*log.lock().unwrap(), vec!["A", "Transport"]);
    }
}
