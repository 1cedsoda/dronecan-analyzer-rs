//! Message filtering functionality

use dronecan_core::message::{Message, Priority};
use std::collections::HashSet;
use std::sync::RwLock;

/// Filter criteria for messages
#[derive(Debug, Clone, Default)]
pub struct FilterCriteria {
    /// Filter by node IDs (empty = all)
    pub node_ids: Vec<u8>,
    
    /// Filter by message type IDs (empty = all)
    pub message_type_ids: Vec<u16>,
    
    /// Filter by minimum priority
    pub min_priority: Option<Priority>,
    
    /// Filter by maximum priority
    pub max_priority: Option<Priority>,
    
    /// Exclude message types
    pub exclude_types: Vec<u16>,
    
    /// Exclude node IDs
    pub exclude_nodes: Vec<u8>,
}

impl FilterCriteria {
    pub fn new() -> Self {
        Self::default()
    }
    
    pub fn with_node_ids(mut self, node_ids: Vec<u8>) -> Self {
        self.node_ids = node_ids;
        self
    }
    
    pub fn with_message_types(mut self, type_ids: Vec<u16>) -> Self {
        self.message_type_ids = type_ids;
        self
    }
    
    pub fn with_min_priority(mut self, priority: Priority) -> Self {
        self.min_priority = Some(priority);
        self
    }
    
    pub fn with_max_priority(mut self, priority: Priority) -> Self {
        self.max_priority = Some(priority);
        self
    }
    
    pub fn exclude_types(mut self, type_ids: Vec<u16>) -> Self {
        self.exclude_types = type_ids;
        self
    }
    
    pub fn exclude_nodes(mut self, node_ids: Vec<u8>) -> Self {
        self.exclude_nodes = node_ids;
        self
    }
}

/// Message filter with dynamic criteria
pub struct MessageFilter {
    criteria: RwLock<FilterCriteria>,
    node_id_set: RwLock<HashSet<u8>>,
    type_id_set: RwLock<HashSet<u16>>,
    exclude_node_set: RwLock<HashSet<u8>>,
    exclude_type_set: RwLock<HashSet<u16>>,
}

impl MessageFilter {
    pub fn new() -> Self {
        Self {
            criteria: RwLock::new(FilterCriteria::default()),
            node_id_set: RwLock::new(HashSet::new()),
            type_id_set: RwLock::new(HashSet::new()),
            exclude_node_set: RwLock::new(HashSet::new()),
            exclude_type_set: RwLock::new(HashSet::new()),
        }
    }
    
    pub fn with_criteria(criteria: FilterCriteria) -> Self {
        let node_id_set = criteria.node_ids.iter().cloned().collect();
        let type_id_set = criteria.message_type_ids.iter().cloned().collect();
        let exclude_node_set = criteria.exclude_nodes.iter().cloned().collect();
        let exclude_type_set = criteria.exclude_types.iter().cloned().collect();
        
        Self {
            criteria: RwLock::new(criteria),
            node_id_set: RwLock::new(node_id_set),
            type_id_set: RwLock::new(type_id_set),
            exclude_node_set: RwLock::new(exclude_node_set),
            exclude_type_set: RwLock::new(exclude_type_set),
        }
    }
    
    /// Update filter criteria
    pub fn update_criteria(&self, criteria: FilterCriteria) {
        let mut node_id_set = self.node_id_set.write().unwrap();
        let mut type_id_set = self.type_id_set.write().unwrap();
        let mut exclude_node_set = self.exclude_node_set.write().unwrap();
        let mut exclude_type_set = self.exclude_type_set.write().unwrap();
        
        node_id_set.clear();
        node_id_set.extend(criteria.node_ids.iter().cloned());
        
        type_id_set.clear();
        type_id_set.extend(criteria.message_type_ids.iter().cloned());
        
        exclude_node_set.clear();
        exclude_node_set.extend(criteria.exclude_nodes.iter().cloned());
        
        exclude_type_set.clear();
        exclude_type_set.extend(criteria.exclude_types.iter().cloned());
        
        *self.criteria.write().unwrap() = criteria;
    }
    
    /// Check if message matches filter criteria
    pub fn matches(&self, message: &Message) -> bool {
        let criteria = self.criteria.read().unwrap();
        
        // Check exclusions first
        if self.exclude_node_set.read().unwrap().contains(&message.source_node_id) {
            return false;
        }
        
        let type_id = message.message_type.type_id();
        if self.exclude_type_set.read().unwrap().contains(&type_id) {
            return false;
        }
        
        // Check node ID filter
        let node_id_set = self.node_id_set.read().unwrap();
        if !node_id_set.is_empty() && !node_id_set.contains(&message.source_node_id) {
            return false;
        }
        
        // Check message type filter
        let type_id_set = self.type_id_set.read().unwrap();
        if !type_id_set.is_empty() && !type_id_set.contains(&type_id) {
            return false;
        }
        
        // Check priority range
        if let Some(min_priority) = criteria.min_priority {
            if message.priority > min_priority {
                return false;
            }
        }
        
        if let Some(max_priority) = criteria.max_priority {
            if message.priority < max_priority {
                return false;
            }
        }
        
        true
    }
    
    /// Get current criteria
    pub fn criteria(&self) -> FilterCriteria {
        self.criteria.read().unwrap().clone()
    }
}

impl Default for MessageFilter {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dronecan_core::message::{MessageType, NodeStatus, Health, Mode};

    #[test]
    fn test_filter_by_node_id() {
        let criteria = FilterCriteria::new().with_node_ids(vec![1, 2, 3]);
        let filter = MessageFilter::with_criteria(criteria);
        
        let message = Message::new(
            Priority::Normal,
            1,
            MessageType::NodeStatus(NodeStatus {
                uptime_sec: 100,
                health: Health::Ok,
                mode: Mode::Operational,
                sub_mode: 0,
                vendor_specific_status_code: 0,
            }),
            0,
        );
        
        assert!(filter.matches(&message));
        
        let message2 = Message::new(
            Priority::Normal,
            5,
            MessageType::NodeStatus(NodeStatus {
                uptime_sec: 100,
                health: Health::Ok,
                mode: Mode::Operational,
                sub_mode: 0,
                vendor_specific_status_code: 0,
            }),
            0,
        );
        
        assert!(!filter.matches(&message2));
    }
}
