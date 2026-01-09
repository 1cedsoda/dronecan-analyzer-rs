//! Message filtering capabilities

use crate::protocol::{Message, MessageType};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

/// Filter configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FilterConfig {
    /// Node IDs to include (empty = all)
    pub node_ids: HashSet<u8>,
    /// Message types to include (empty = all)
    pub message_types: HashSet<String>,
    /// Minimum priority level (0-7)
    pub min_priority: u8,
    /// Maximum priority level (0-7)
    pub max_priority: u8,
}

impl Default for FilterConfig {
    fn default() -> Self {
        Self {
            node_ids: HashSet::new(),
            message_types: HashSet::new(),
            min_priority: 0,
            max_priority: 7,
        }
    }
}

/// Message filter
pub struct MessageFilter {
    config: FilterConfig,
}

impl MessageFilter {
    pub fn new(config: FilterConfig) -> Self {
        Self { config }
    }

    /// Check if a message passes the filter
    pub fn matches(&self, message: &Message) -> bool {
        // Check node ID
        if !self.config.node_ids.is_empty()
            && !self.config.node_ids.contains(&message.source_node_id)
        {
            return false;
        }

        // Check message type
        if !self.config.message_types.is_empty() {
            let type_name = message.message_type.type_name();
            if !self.config.message_types.contains(type_name) {
                return false;
            }
        }

        // Check priority
        let priority = message.priority as u8;
        if priority < self.config.min_priority || priority > self.config.max_priority {
            return false;
        }

        true
    }

    /// Update filter configuration
    pub fn update_config(&mut self, config: FilterConfig) {
        self.config = config;
    }

    /// Get current configuration
    pub fn config(&self) -> &FilterConfig {
        &self.config
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::protocol::{Priority, NodeStatus};

    #[test]
    fn test_filter_all_pass() {
        let filter = MessageFilter::new(FilterConfig::default());
        let message = Message {
            priority: Priority::Nominal,
            source_node_id: 42,
            message_type: MessageType::NodeStatus(NodeStatus {
                uptime_sec: 100,
                health: 0,
                mode: 0,
                sub_mode: 0,
                vendor_specific_status_code: 0,
            }),
            timestamp: chrono::Utc::now(),
        };
        
        assert!(filter.matches(&message));
    }

    #[test]
    fn test_filter_node_id() {
        let mut config = FilterConfig::default();
        config.node_ids.insert(42);
        
        let filter = MessageFilter::new(config);
        let message = Message {
            priority: Priority::Nominal,
            source_node_id: 24,
            message_type: MessageType::NodeStatus(NodeStatus {
                uptime_sec: 100,
                health: 0,
                mode: 0,
                sub_mode: 0,
                vendor_specific_status_code: 0,
            }),
            timestamp: chrono::Utc::now(),
        };
        
        assert!(!filter.matches(&message));
    }
}
