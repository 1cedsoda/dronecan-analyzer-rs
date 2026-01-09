//! Real-time DroneCAN message monitoring engine
//!
//! Provides concurrent message processing with filtering and live statistics.

use dronecan_core::*;
use dronecan_parser::Parser;
use futures::Stream;
use std::collections::HashMap;
use std::pin::Pin;
use std::sync::Arc;
use std::task::{Context, Poll};
use tokio::sync::{broadcast, mpsc};
use tracing::{debug, error, info};

pub mod filter;
pub mod stats;
pub mod recorder;

pub use filter::{MessageFilter, FilterCriteria};
pub use stats::{Statistics, MessageStats};
pub use recorder::Recorder;

/// Monitor configuration
#[derive(Debug, Clone)]
pub struct MonitorConfig {
    /// Buffer size for message channels
    pub channel_buffer_size: usize,
    
    /// Enable statistics collection
    pub enable_stats: bool,
    
    /// Enable message recording
    pub enable_recording: bool,
    
    /// Maximum messages to buffer
    pub max_buffer_size: usize,
}

impl Default for MonitorConfig {
    fn default() -> Self {
        Self {
            channel_buffer_size: 1000,
            enable_stats: true,
            enable_recording: false,
            max_buffer_size: 100_000,
        }
    }
}

/// Real-time message monitor
pub struct Monitor {
    config: MonitorConfig,
    parser: Parser,
    filter: Arc<MessageFilter>,
    stats: Arc<Statistics>,
    message_tx: broadcast::Sender<Arc<Message>>,
    message_rx: broadcast::Receiver<Arc<Message>>,
}

impl Monitor {
    pub fn new(config: MonitorConfig) -> Self {
        let (tx, rx) = broadcast::channel(config.channel_buffer_size);
        
        Self {
            config,
            parser: Parser::new(),
            filter: Arc::new(MessageFilter::new()),
            stats: Arc::new(Statistics::new()),
            message_tx: tx,
            message_rx: rx,
        }
    }
    
    /// Process a CAN frame
    pub async fn process_frame(&mut self, frame: CanFrame) -> Result<()> {
        if let Some(message) = self.parser.parse_frame(&frame)? {
            self.handle_message(message).await?;
        }
        Ok(())
    }
    
    /// Handle a parsed message
    async fn handle_message(&mut self, message: Message) -> Result<()> {
        // Apply filter
        if !self.filter.matches(&message) {
            debug!("Message filtered out: {}", message);
            return Ok(());
        }
        
        // Update statistics
        if self.config.enable_stats {
            self.stats.record_message(&message);
        }
        
        // Broadcast to subscribers
        let arc_msg = Arc::new(message);
        if let Err(e) = self.message_tx.send(arc_msg.clone()) {
            error!("Failed to broadcast message: {}", e);
        }
        
        Ok(())
    }
    
    /// Subscribe to messages
    pub fn subscribe(&self) -> broadcast::Receiver<Arc<Message>> {
        self.message_tx.subscribe()
    }
    
    /// Get message filter
    pub fn filter(&self) -> Arc<MessageFilter> {
        Arc::clone(&self.filter)
    }
    
    /// Get statistics
    pub fn statistics(&self) -> Arc<Statistics> {
        Arc::clone(&self.stats)
    }
    
    /// Get current message count
    pub fn message_count(&self) -> u64 {
        self.stats.total_messages()
    }
}

/// Message stream wrapper
pub struct MessageStream {
    rx: broadcast::Receiver<Arc<Message>>,
}

impl MessageStream {
    pub fn new(rx: broadcast::Receiver<Arc<Message>>) -> Self {
        Self { rx }
    }
}

impl Stream for MessageStream {
    type Item = Arc<Message>;
    
    fn poll_next(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        match self.rx.try_recv() {
            Ok(msg) => Poll::Ready(Some(msg)),
            Err(broadcast::error::TryRecvError::Empty) => {
                cx.waker().wake_by_ref();
                Poll::Pending
            }
            Err(broadcast::error::TryRecvError::Closed) => Poll::Ready(None),
            Err(broadcast::error::TryRecvError::Lagged(_)) => {
                cx.waker().wake_by_ref();
                Poll::Pending
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_monitor_creation() {
        let config = MonitorConfig::default();
        let monitor = Monitor::new(config);
        assert_eq!(monitor.message_count(), 0);
    }
}
