//! Async message streaming

use crate::{Monitor, MonitorError, MonitorResult};
use dronecan_core::CanFrame;
use dronecan_parser::ParsedMessage;
use futures::Stream;
use std::pin::Pin;
use std::sync::Arc;
use std::task::{Context, Poll};
use tokio::sync::broadcast;

/// Async stream of parsed messages
pub struct MessageStream {
    monitor: Arc<Monitor>,
    receiver: broadcast::Receiver<ParsedMessage>,
}

impl MessageStream {
    pub fn new(monitor: Arc<Monitor>) -> Self {
        let receiver = monitor.subscribe();
        Self { monitor, receiver }
    }

    pub fn monitor(&self) -> &Arc<Monitor> {
        &self.monitor
    }
}

impl Stream for MessageStream {
    type Item = ParsedMessage;

    fn poll_next(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        match self.receiver.try_recv() {
            Ok(msg) => Poll::Ready(Some(msg)),
            Err(broadcast::error::TryRecvError::Empty) => {
                cx.waker().wake_by_ref();
                Poll::Pending
            }
            Err(_) => Poll::Ready(None),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::MonitorConfig;

    #[tokio::test]
    async fn test_stream_creation() {
        let config = MonitorConfig::default();
        let monitor = Arc::new(Monitor::new(config));
        let _stream = MessageStream::new(monitor);
    }
}
