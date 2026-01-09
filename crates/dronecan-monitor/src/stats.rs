//! Message statistics tracking

use dashmap::DashMap;
use dronecan_core::message::Message;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

/// Per-message-type statistics
#[derive(Debug, Clone)]
pub struct MessageStats {
    pub count: u64,
    pub bytes: u64,
    pub first_seen: Instant,
    pub last_seen: Instant,
    pub rate_hz: f64,
}

impl MessageStats {
    pub fn new() -> Self {
        let now = Instant::now();
        Self {
            count: 0,
            bytes: 0,
            first_seen: now,
            last_seen: now,
            rate_hz: 0.0,
        }
    }
    
    pub fn update(&mut self, _message: &Message) {
        self.count += 1;
        self.last_seen = Instant::now();
        
        let duration = self.last_seen.duration_since(self.first_seen).as_secs_f64();
        if duration > 0.0 {
            self.rate_hz = self.count as f64 / duration;
        }
    }
}

impl Default for MessageStats {
    fn default() -> Self {
        Self::new()
    }
}

/// Global statistics tracker
pub struct Statistics {
    total_messages: AtomicU64,
    total_bytes: AtomicU64,
    start_time: Instant,
    
    // Per-node statistics
    node_stats: DashMap<u8, MessageStats>,
    
    // Per-type statistics
    type_stats: DashMap<u16, MessageStats>,
    
    // Per-node-per-type statistics
    detailed_stats: DashMap<(u8, u16), MessageStats>,
}

impl Statistics {
    pub fn new() -> Self {
        Self {
            total_messages: AtomicU64::new(0),
            total_bytes: AtomicU64::new(0),
            start_time: Instant::now(),
            node_stats: DashMap::new(),
            type_stats: DashMap::new(),
            detailed_stats: DashMap::new(),
        }
    }
    
    /// Record a message
    pub fn record_message(&self, message: &Message) {
        self.total_messages.fetch_add(1, Ordering::Relaxed);
        
        let type_id = message.message_type.type_id();
        
        // Update node stats
        self.node_stats
            .entry(message.source_node_id)
            .or_insert_with(MessageStats::new)
            .update(message);
        
        // Update type stats
        self.type_stats
            .entry(type_id)
            .or_insert_with(MessageStats::new)
            .update(message);
        
        // Update detailed stats
        self.detailed_stats
            .entry((message.source_node_id, type_id))
            .or_insert_with(MessageStats::new)
            .update(message);
    }
    
    /// Get total message count
    pub fn total_messages(&self) -> u64 {
        self.total_messages.load(Ordering::Relaxed)
    }
    
    /// Get total bytes processed
    pub fn total_bytes(&self) -> u64 {
        self.total_bytes.load(Ordering::Relaxed)
    }
    
    /// Get overall message rate
    pub fn message_rate(&self) -> f64 {
        let duration = self.start_time.elapsed().as_secs_f64();
        if duration > 0.0 {
            self.total_messages() as f64 / duration
        } else {
            0.0
        }
    }
    
    /// Get uptime
    pub fn uptime(&self) -> Duration {
        self.start_time.elapsed()
    }
    
    /// Get statistics for a specific node
    pub fn node_stats(&self, node_id: u8) -> Option<MessageStats> {
        self.node_stats.get(&node_id).map(|entry| entry.clone())
    }
    
    /// Get statistics for a specific message type
    pub fn type_stats(&self, type_id: u16) -> Option<MessageStats> {
        self.type_stats.get(&type_id).map(|entry| entry.clone())
    }
    
    /// Get all node statistics
    pub fn all_node_stats(&self) -> Vec<(u8, MessageStats)> {
        self.node_stats
            .iter()
            .map(|entry| (*entry.key(), entry.value().clone()))
            .collect()
    }
    
    /// Get all type statistics
    pub fn all_type_stats(&self) -> Vec<(u16, MessageStats)> {
        self.type_stats
            .iter()
            .map(|entry| (*entry.key(), entry.value().clone()))
            .collect()
    }
    
    /// Reset all statistics
    pub fn reset(&self) {
        self.total_messages.store(0, Ordering::Relaxed);
        self.total_bytes.store(0, Ordering::Relaxed);
        self.node_stats.clear();
        self.type_stats.clear();
        self.detailed_stats.clear();
    }
    
    /// Get summary report
    pub fn summary(&self) -> StatisticsSummary {
        StatisticsSummary {
            total_messages: self.total_messages(),
            total_bytes: self.total_bytes(),
            message_rate: self.message_rate(),
            uptime: self.uptime(),
            unique_nodes: self.node_stats.len(),
            unique_types: self.type_stats.len(),
        }
    }
}

impl Default for Statistics {
    fn default() -> Self {
        Self::new()
    }
}

/// Summary of statistics
#[derive(Debug, Clone)]
pub struct StatisticsSummary {
    pub total_messages: u64,
    pub total_bytes: u64,
    pub message_rate: f64,
    pub uptime: Duration,
    pub unique_nodes: usize,
    pub unique_types: usize,
}

impl std::fmt::Display for StatisticsSummary {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        writeln!(f, "=== DroneCAN Statistics ===")?;
        writeln!(f, "Uptime: {:.2}s", self.uptime.as_secs_f64())?;
        writeln!(f, "Total Messages: {}", self.total_messages)?;
        writeln!(f, "Total Bytes: {}", self.total_bytes)?;
        writeln!(f, "Message Rate: {:.2} Hz", self.message_rate)?;
        writeln!(f, "Unique Nodes: {}", self.unique_nodes)?;
        writeln!(f, "Unique Message Types: {}", self.unique_types)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dronecan_core::message::{MessageType, Priority};

    #[test]
    fn test_statistics() {
        let stats = Statistics::new();
        assert_eq!(stats.total_messages(), 0);
        assert_eq!(stats.message_rate(), 0.0);
    }
}
