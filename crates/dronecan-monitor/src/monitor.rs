//! Main monitoring engine implementation

use crate::{MessageFilter, MessageStats, MonitorError, MonitorResult};
use dronecan_core::CanFrame;
use dronecan_parser::{MessageParser, ParsedMessage};
use std::sync::Arc;
use tokio::sync::{broadcast, mpsc, RwLock};
use tracing::{debug, info, warn};

/// Monitor configuration
#[derive(Debug, Clone)]
pub struct MonitorConfig {
    pub buffer_size: usize,
    pub enable_stats: bool,
    pub enable_filtering: bool,
    pub max_pending_transfers: usize,
}

impl Default for MonitorConfig {
    fn default() -> Self {
        Self {
            buffer_size: 10000,
            enable_stats: true,
            enable_filtering: true,
            max_pending_transfers: 100,
        }
    }
}

/// Real-time message monitor
pub struct Monitor {
    config: MonitorConfig,
    parser: Arc<RwLock<MessageParser>>,
    filter: Arc<RwLock<MessageFilter>>,
    stats: Arc<RwLock<MessageStats>>,
    message_tx: broadcast::Sender<ParsedMessage>,
}

impl Monitor {
    pub fn new(config: MonitorConfig) -> Self {
        let (message_tx, _) = broadcast::channel(config.buffer_size);

        Self {
            config,
            parser: Arc::new(RwLock::new(MessageParser::new())),
            filter: Arc::new(RwLock::new(MessageFilter::new())),
            stats: Arc::new(RwLock::new(MessageStats::new())),
            message_tx,
        }
    }

    /// Subscribe to parsed messages
    pub fn subscribe(&self) -> broadcast::Receiver<ParsedMessage> {
        self.message_tx.subscribe()
    }

    /// Process a single CAN frame
    pub async fn process_frame(&self, frame: CanFrame) -> MonitorResult<()> {
        let mut parser = self.parser.write().await;
        
        match parser.parse_frame(frame) {
            Ok(Some(parsed)) => {
                // Update statistics
                if self.config.enable_stats {
                    let mut stats = self.stats.write().await;
                    stats.record_message(&parsed.message);
                }

                // Apply filters
                if self.config.enable_filtering {
                    let filter = self.filter.read().await;
                    if !filter.matches(&parsed.message) {
                        return Ok(());
                    }
                }

                // Broadcast to subscribers
                if self.message_tx.receiver_count() > 0 {
                    let _ = self.message_tx.send(parsed);
                }

                Ok(())
            }
            Ok(None) => Ok(()), // Incomplete transfer
            Err(e) => {
                warn!("Parse error: {}", e);
                Err(MonitorError::Parser(e))
            }
        }
    }

    /// Get current statistics
    pub async fn get_stats(&self) -> MessageStats {
        self.stats.read().await.clone()
    }

    /// Update filter criteria
    pub async fn update_filter(&self, filter: MessageFilter) {
        let mut current_filter = self.filter.write().await;
        *current_filter = filter;
        info!("Filter updated");
    }

    /// Reset statistics
    pub async fn reset_stats(&self) {
        let mut stats = self.stats.write().await;
        *stats = MessageStats::new();
        info!("Statistics reset");
    }

    /// Get parser statistics
    pub async fn get_parser_stats(&self) -> (u64, u64, u64) {
        self.parser.read().await.stats()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dronecan_core::{FrameId, Priority};

    #[tokio::test]
    async fn test_monitor_creation() {
        let config = MonitorConfig::default();
        let monitor = Monitor::new(config);
        
        let stats = monitor.get_stats().await;
        assert_eq!(stats.total_messages(), 0);
    }

    #[tokio::test]
    async fn test_frame_processing() {
        let config = MonitorConfig::default();
        let monitor = Monitor::new(config);
        
        let frame_id = FrameId::message(Priority::Medium as u8, 341, 42).unwrap();
        let data = vec![1, 2, 3, 4, 5, 6, 7, 0xE0];
        let frame = CanFrame::new(frame_id, data, 1000).unwrap();

        monitor.process_frame(frame).await.unwrap();
        
        let stats = monitor.get_stats().await;
        assert_eq!(stats.total_messages(), 1);
    }
}
