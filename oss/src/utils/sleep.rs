use std::time::Duration;

pub(crate) async fn sleep_with_context(dur: Duration) {
    tokio::time::sleep(dur).await;
}
