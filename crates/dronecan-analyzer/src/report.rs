//! Analysis report generation

use dronecan_core::message::Message;
use dronecan_monitor::{Statistics, StatisticsSummary};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Analysis report
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnalysisReport {
    pub summary: StatisticsSummary,
    pub node_breakdown: HashMap<u8, NodeReport>,
    pub message_type_breakdown: HashMap<u16, TypeReport>,
    pub timeline: Vec<TimelineEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NodeReport {
    pub node_id: u8,
    pub message_count: u64,
    pub message_types: Vec<u16>,
    pub first_seen: String,
    pub last_seen: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TypeReport {
    pub type_id: u16,
    pub type_name: String,
    pub count: u64,
    pub nodes: Vec<u8>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TimelineEntry {
    pub timestamp: String,
    pub node_id: u8,
    pub type_id: u16,
}

impl AnalysisReport {
    pub fn from_messages_and_stats(messages: Vec<Message>, stats: &Statistics) -> Self {
        let summary = stats.summary();
        
        let mut node_breakdown = HashMap::new();
        for (node_id, node_stats) in stats.all_node_stats() {
            node_breakdown.insert(
                node_id,
                NodeReport {
                    node_id,
                    message_count: node_stats.count,
                    message_types: vec![],
                    first_seen: format!("{:?}", node_stats.first_seen),
                    last_seen: format!("{:?}", node_stats.last_seen),
                },
            );
        }
        
        let mut message_type_breakdown = HashMap::new();
        for (type_id, type_stats) in stats.all_type_stats() {
            message_type_breakdown.insert(
                type_id,
                TypeReport {
                    type_id,
                    type_name: "Unknown".to_string(),
                    count: type_stats.count,
                    nodes: vec![],
                },
            );
        }
        
        let timeline: Vec<_> = messages
            .iter()
            .map(|msg| TimelineEntry {
                timestamp: msg.timestamp.to_rfc3339(),
                node_id: msg.source_node_id,
                type_id: msg.message_type.type_id(),
            })
            .collect();
        
        Self {
            summary,
            node_breakdown,
            message_type_breakdown,
            timeline,
        }
    }
    
    /// Generate a text report
    pub fn to_text(&self) -> String {
        let mut output = String::new();
        
        output.push_str(&format!("{}\n", self.summary));
        output.push_str("\n=== Node Breakdown ===\n");
        for (node_id, report) in &self.node_breakdown {
            output.push_str(&format!(
                "Node {}: {} messages\n",
                node_id, report.message_count
            ));
        }
        
        output.push_str("\n=== Message Type Breakdown ===\n");
        for (type_id, report) in &self.message_type_breakdown {
            output.push_str(&format!(
                "Type {}: {} messages ({})\n",
                type_id, report.count, report.type_name
            ));
        }
        
        output
    }
}
