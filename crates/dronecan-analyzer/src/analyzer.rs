//! Main analyzer implementation

use crate::{AnalyzerError, AnalyzerResult};
use dronecan_core::{Message, MessageType};
use dronecan_monitor::MessageStats;
use std::collections::HashMap;
use std::time::{Duration, Instant};

/// Analysis results
#[derive(Debug, Clone)]
pub struct AnalysisResult {
    pub duration: Duration,
    pub total_messages: u64,
    pub unique_nodes: usize,
    pub message_types: HashMap<MessageType, u64>,
    pub anomalies: Vec<Anomaly>,
    pub performance_metrics: PerformanceReport,
}

#[derive(Debug, Clone)]
pub struct Anomaly {
    pub severity: Severity,
    pub description: String,
    pub timestamp: Instant,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Severity {
    Info,
    Warning,
    Error,
    Critical,
}

#[derive(Debug, Clone)]
pub struct PerformanceReport {
    pub avg_latency_us: f64,
    pub max_latency_us: u64,
    pub throughput_msg_per_sec: f64,
}

/// Message analyzer
pub struct Analyzer {
    start_time: Instant,
    messages: Vec<Message>,
    anomalies: Vec<Anomaly>,
}

impl Analyzer {
    pub fn new() -> Self {
        Self {
            start_time: Instant::now(),
            messages: Vec::new(),
            anomalies: Vec::new(),
        }
    }

    /// Add message for analysis
    pub fn add_message(&mut self, message: Message) {
        self.messages.push(message);
        self.detect_anomalies();
    }

    /// Perform analysis
    pub fn analyze(&self) -> AnalysisResult {
        let duration = self.start_time.elapsed();
        let total_messages = self.messages.len() as u64;

        // Count message types
        let mut message_types = HashMap::new();
        for msg in &self.messages {
            *message_types.entry(msg.message_type).or_insert(0) += 1;
        }

        // Count unique nodes
        let unique_nodes = self.messages
            .iter()
            .map(|m| m.source_node_id)
            .collect::<std::collections::HashSet<_>>()
            .len();

        // Calculate performance metrics
        let throughput = total_messages as f64 / duration.as_secs_f64();
        
        let performance_metrics = PerformanceReport {
            avg_latency_us: 0.0, // Would calculate from timestamps
            max_latency_us: 0,
            throughput_msg_per_sec: throughput,
        };

        AnalysisResult {
            duration,
            total_messages,
            unique_nodes,
            message_types,
            anomalies: self.anomalies.clone(),
            performance_metrics,
        }
    }

    fn detect_anomalies(&mut self) {
        // Simple anomaly detection
        // In a real implementation, this would be more sophisticated
        
        if self.messages.len() > 1000 {
            let recent = &self.messages[self.messages.len() - 100..];
            
            // Check for excessive errors
            let error_count = recent.iter().filter(|m| {
                matches!(m.message_type, MessageType::Panic)
            }).count();

            if error_count > 10 {
                self.anomalies.push(Anomaly {
                    severity: Severity::Critical,
                    description: format!("High error rate detected: {} errors in last 100 messages", error_count),
                    timestamp: Instant::now(),
                });
            }
        }
    }

    /// Reset analyzer state
    pub fn reset(&mut self) {
        self.start_time = Instant::now();
        self.messages.clear();
        self.anomalies.clear();
    }
}

impl Default for Analyzer {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bytes::Bytes;
    use chrono::Utc;

    #[test]
    fn test_analyzer() {
        let mut analyzer = Analyzer::new();
        
        let message = Message {
            message_type: MessageType::NodeStatus,
            priority: 16,
            source_node_id: 42,
            destination_node_id: None,
            transfer_id: 0,
            payload: Bytes::new(),
            timestamp: Utc::now(),
        };

        analyzer.add_message(message);
        
        let result = analyzer.analyze();
        assert_eq!(result.total_messages, 1);
        assert_eq!(result.unique_nodes, 1);
    }
}
