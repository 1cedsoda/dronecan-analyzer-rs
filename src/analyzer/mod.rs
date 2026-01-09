//! Message analysis and statistics

use crate::protocol::Message;
use dashmap::DashMap;
use parking_lot::RwLock;
use std::sync::Arc;
use std::time::{Duration, Instant};

pub mod statistics;
pub mod performance;

pub use statistics::{MessageStatistics, NodeStatistics};
pub use performance::PerformanceMonitor;

/// Message analyzer
pub struct MessageAnalyzer {
    stats: Arc<RwLock<MessageStatistics>>,
    performance: Arc<RwLock<PerformanceMonitor>>,
    start_time: Instant,
}

impl MessageAnalyzer {
    pub fn new() -> Self {
        Self {
            stats: Arc::new(RwLock::new(MessageStatistics::new())),
            performance: Arc::new(RwLock::new(PerformanceMonitor::new())),
            start_time: Instant::now(),
        }
    }

    /// Analyze a message
    pub fn analyze(&self, message: &Message) {
        self.stats.write().record_message(message);
        self.performance.write().record_message(message);
    }

    /// Get current statistics
    pub fn get_statistics(&self) -> MessageStatistics {
        self.stats.read().clone()
    }

    /// Get performance metrics
    pub fn get_performance(&self) -> performance::PerformanceMetrics {
        self.performance.read().get_metrics()
    }

    /// Get uptime
    pub fn uptime(&self) -> Duration {
        self.start_time.elapsed()
    }

    /// Reset statistics
    pub fn reset(&self) {
        self.stats.write().reset();
        self.performance.write().reset();
    }
}

impl Default for MessageAnalyzer {
    fn default() -> Self {
        Self::new()
    }
}
