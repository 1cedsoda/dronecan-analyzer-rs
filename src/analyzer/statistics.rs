//! Message statistics collection

use crate::protocol::Message;
use dashmap::DashMap;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Statistics for a single node
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NodeStatistics {
    pub node_id: u8,
    pub message_count: u64,
    pub message_types: HashMap<String, u64>,
    pub last_seen: chrono::DateTime<chrono::Utc>,
}

impl NodeStatistics {
    pub fn new(node_id: u8) -> Self {
        Self {
            node_id,
            message_count: 0,
            message_types: HashMap::new(),
            last_seen: chrono::Utc::now(),
        }
    }

    pub fn record_message(&mut self, message: &Message) {
        self.message_count += 1;
        *self
            .message_types
            .entry(message.message_type.type_name().to_string())
            .or_insert(0) += 1;
        self.last_seen = message.timestamp;
    }
}

/// Overall message statistics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MessageStatistics {
    pub total_messages: u64,
    pub messages_by_type: HashMap<String, u64>,
    pub messages_by_priority: HashMap<u8, u64>,
    pub node_stats: HashMap<u8, NodeStatistics>,
    pub start_time: chrono::DateTime<chrono::Utc>,
}

impl MessageStatistics {
    pub fn new() -> Self {
        Self {
            total_messages: 0,
            messages_by_type: HashMap::new(),
            messages_by_priority: HashMap::new(),
            node_stats: HashMap::new(),
            start_time: chrono::Utc::now(),
        }
    }

    pub fn record_message(&mut self, message: &Message) {
        self.total_messages += 1;

        // Record by type
        *self
            .messages_by_type
            .entry(message.message_type.type_name().to_string())
            .or_insert(0) += 1;

        // Record by priority
        *self
            .messages_by_priority
            .entry(message.priority as u8)
            .or_insert(0) += 1;

        // Record node statistics
        self.node_stats
            .entry(message.source_node_id)
            .or_insert_with(|| NodeStatistics::new(message.source_node_id))
            .record_message(message);
    }

    pub fn reset(&mut self) {
        self.total_messages = 0;
        self.messages_by_type.clear();
        self.messages_by_priority.clear();
        self.node_stats.clear();
        self.start_time = chrono::Utc::now();
    }

    pub fn uptime(&self) -> chrono::Duration {
        chrono::Utc::now().signed_duration_since(self.start_time)
    }

    pub fn active_nodes(&self) -> usize {
        self.node_stats.len()
    }

    pub fn messages_per_second(&self) -> f64 {
        let uptime_secs = self.uptime().num_seconds() as f64;
        if uptime_secs > 0.0 {
            self.total_messages as f64 / uptime_secs
        } else {
            0.0
        }
    }
}

impl Default for MessageStatistics {
    fn default() -> Self {
        Self::new()
    }
}
