//! Real-time monitoring and display

use crate::analyzer::MessageAnalyzer;
use crate::protocol::Message;
use parking_lot::RwLock;
use std::sync::Arc;
use tokio::sync::mpsc;
use tokio::time::{interval, Duration};
use tracing::{info, debug};

pub mod display;
pub mod realtime;

pub use display::DisplayMode;
pub use realtime::RealtimeMonitor;

/// Monitor configuration
#[derive(Debug, Clone)]
pub struct MonitorConfig {
    pub update_interval: Duration,
    pub display_mode: DisplayMode,
    pub max_messages_displayed: usize,
}

impl Default for MonitorConfig {
    fn default() -> Self {
        Self {
            update_interval: Duration::from_millis(100),
            display_mode: DisplayMode::Table,
            max_messages_displayed: 50,
        }
    }
}

/// Message monitor
pub struct MessageMonitor {
    analyzer: Arc<MessageAnalyzer>,
    messages: Arc<RwLock<Vec<Message>>>,
    config: MonitorConfig,
}

impl MessageMonitor {
    pub fn new(config: MonitorConfig) -> Self {
        Self {
            analyzer: Arc::new(MessageAnalyzer::new()),
            messages: Arc::new(RwLock::new(Vec::new())),
            config,
        }
    }

    /// Process incoming messages
    pub async fn process_messages(
        &self,
        mut receiver: mpsc::Receiver<Message>,
    ) {
        while let Some(message) = receiver.recv().await {
            // Analyze message
            self.analyzer.analyze(&message);
            
            // Store message for display
            let mut messages = self.messages.write();
            messages.push(message);
            
            // Keep only recent messages
            if messages.len() > self.config.max_messages_displayed {
                messages.remove(0);
            }
        }
    }

    /// Get analyzer
    pub fn analyzer(&self) -> &MessageAnalyzer {
        &self.analyzer
    }

    /// Get recent messages
    pub fn recent_messages(&self) -> Vec<Message> {
        self.messages.read().clone()
    }

    /// Clear messages
    pub fn clear_messages(&self) {
        self.messages.write().clear();
    }
}
