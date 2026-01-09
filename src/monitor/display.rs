//! Display modes for monitoring

use crate::analyzer::{MessageStatistics, performance::PerformanceMetrics};
use crate::protocol::Message;
use serde::{Deserialize, Serialize};

/// Display mode
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DisplayMode {
    /// Table format
    Table,
    /// JSON format
    Json,
    /// Compact format
    Compact,
    /// Detailed format
    Detailed,
}

impl DisplayMode {
    pub fn from_str(s: &str) -> Option<Self> {
        match s.to_lowercase().as_str() {
            "table" => Some(DisplayMode::Table),
            "json" => Some(DisplayMode::Json),
            "compact" => Some(DisplayMode::Compact),
            "detailed" => Some(DisplayMode::Detailed),
            _ => None,
        }
    }
}

/// Format a message for display
pub fn format_message(message: &Message, mode: DisplayMode) -> String {
    match mode {
        DisplayMode::Json => {
            serde_json::to_string_pretty(message).unwrap_or_else(|_| "Error".to_string())
        }
        DisplayMode::Table => {
            format!(
                "{} | {:3} | {:?} | {:20} |",
                message.timestamp.format("%H:%M:%S%.3f"),
                message.source_node_id,
                message.priority,
                message.message_type.type_name()
            )
        }
        DisplayMode::Compact => {
            format!(
                "[{}] Node {} - {}",
                message.timestamp.format("%H:%M:%S"),
                message.source_node_id,
                message.message_type.type_name()
            )
        }
        DisplayMode::Detailed => {
            format!(
                "Timestamp: {}\nNode: {}\nPriority: {:?}\nType: {}\nData: {:?}\n",
                message.timestamp,
                message.source_node_id,
                message.priority,
                message.message_type.type_name(),
                message.message_type
            )
        }
    }
}

/// Format statistics for display
pub fn format_statistics(stats: &MessageStatistics, perf: &PerformanceMetrics) -> String {
    let mut output = String::new();
    
    output.push_str(&format!("\n=== DroneCAN Analyzer Statistics ===\n"));
    output.push_str(&format!("Uptime: {} seconds\n", stats.uptime().num_seconds()));
    output.push_str(&format!("Total Messages: {}\n", stats.total_messages));
    output.push_str(&format!("Messages/sec: {:.2}\n", stats.messages_per_second()));
    output.push_str(&format!("Active Nodes: {}\n", stats.active_nodes()));
    
    output.push_str(&format!("\n=== Performance Metrics ===\n"));
    output.push_str(&format!("Msg Rate: {:.2} msg/s\n", perf.messages_per_second));
    output.push_str(&format!("Throughput: {:.2} bytes/s\n", perf.bytes_per_second));
    output.push_str(&format!("Avg Latency: {:.2} µs\n", perf.average_latency_us));
    output.push_str(&format!("Min Latency: {:.2} µs\n", perf.min_latency_us));
    output.push_str(&format!("Max Latency: {:.2} µs\n", perf.max_latency_us));
    
    output.push_str(&format!("\n=== Messages by Type ===\n"));
    let mut type_counts: Vec<_> = stats.messages_by_type.iter().collect();
    type_counts.sort_by(|a, b| b.1.cmp(a.1));
    for (msg_type, count) in type_counts.iter().take(10) {
        output.push_str(&format!("  {}: {}\n", msg_type, count));
    }
    
    output.push_str(&format!("\n=== Top Nodes ===\n"));
    let mut node_counts: Vec<_> = stats
        .node_stats
        .iter()
        .map(|(id, stats)| (*id, stats.message_count))
        .collect();
    node_counts.sort_by(|a, b| b.1.cmp(&a.1));
    for (node_id, count) in node_counts.iter().take(10) {
        output.push_str(&format!("  Node {}: {} messages\n", node_id, count));
    }
    
    output
}
