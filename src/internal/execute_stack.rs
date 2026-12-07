use std::sync::Arc;

use super::{ExecuteContext, ExecuteMiddleware};
use crate::transport::{RequestMessage, ResponseMessage};

/// A factory that wraps the next middleware into a new one.
pub type MiddlewareFactory =
    Arc<dyn Fn(Arc<dyn ExecuteMiddleware>) -> Arc<dyn ExecuteMiddleware> + Send + Sync>;

/// The executor stack: a terminal transport middleware plus a list of
/// middleware factories.
///
/// Factories are pushed in outer-to-inner order during construction, then
/// [`ExecuteStack::apply`] folds them once into a fixed handler chain. After
/// `apply` the stack is immutable and shared; [`ExecuteStack::execute`] runs
/// the prebuilt chain directly.
pub struct ExecuteStack {
    transport: Arc<dyn ExecuteMiddleware>,
    stack: Vec<(MiddlewareFactory, &'static str)>,
    handler: Option<Arc<dyn ExecuteMiddleware>>,
}

impl ExecuteStack {
    pub fn new(transport: Arc<dyn ExecuteMiddleware>) -> Self {
        Self {
            transport,
            stack: Vec::new(),
            handler: None,
        }
    }

    /// Pushes a middleware factory onto the stack. The first pushed factory
    /// becomes the outermost middleware. Pushing only appends; the chain is
    /// (re)built by [`ExecuteStack::apply`].
    pub fn push(&mut self, create: MiddlewareFactory, name: &'static str) {
        self.stack.push((create, name));
    }

    /// Folds the pushed factories into the final handler chain, wrapping the
    /// transport from the last pushed to the first. Called once at the end of
    /// client construction.
    pub fn apply(&mut self) {
        let mut inner = self.transport.clone();
        for (create, _name) in self.stack.iter().rev() {
            inner = create(inner);
        }
        self.handler = Some(inner);
    }

    /// Executes the request through the prebuilt middleware chain.
    ///
    /// # Panics
    ///
    /// Panics if [`ExecuteStack::apply`] has not been called.
    pub async fn execute(
        &self,
        request: &mut RequestMessage,
        context: &mut ExecuteContext,
    ) -> Result<ResponseMessage, Box<dyn std::error::Error + Send + Sync>> {
        self.handler
            .as_ref()
            .expect("ExecuteStack::apply has not been called")
            .execute(request, context)
            .await
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;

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
        stack.apply();

        let mut context = ExecuteContext::default();
        stack.execute(&mut request(), &mut context).await.unwrap();

        // First pushed (A) is outermost.
        assert_eq!(*log.lock().unwrap(), vec!["A", "B", "Transport"]);
    }

    #[tokio::test]
    async fn test_stack_apply_finalizes_chain() {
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
        stack.apply();

        let mut context = ExecuteContext::default();
        stack.execute(&mut request(), &mut context).await.unwrap();
        assert_eq!(*log.lock().unwrap(), vec!["A", "Transport"]);

        // Pushing after apply does not rebuild the chain until apply runs again.
        log.lock().unwrap().clear();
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
        stack.execute(&mut request(), &mut context).await.unwrap();
        assert_eq!(*log.lock().unwrap(), vec!["A", "Transport"]);

        log.lock().unwrap().clear();
        stack.apply();
        stack.execute(&mut request(), &mut context).await.unwrap();
        assert_eq!(*log.lock().unwrap(), vec!["A", "B", "Transport"]);
    }
}
