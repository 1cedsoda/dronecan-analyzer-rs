#!/bin/bash
set -e

GREEN='\033[0;32m'
BLUE='\033[0;34m'
NC='\033[0m'

# ============================================================================
# CRATE 3: dronecan-monitor
# ============================================================================
echo -e "${GREEN}Creating dronecan-monitor...${NC}"

cat > crates/dronecan-monitor/Cargo.toml << 'EOF'
[package]
name = "dronecan-monitor"
version.workspace = true
edition.workspace = true
authors.workspace = true
license.workspace = true
repository.workspace = true
description = "Real-time DroneCAN message monitoring with filtering"

[dependencies]
dronecan-core = { path = "../dronecan-core" }
dronecan-parser = { path = "../dronecan-parser" }
tokio = { workspace = true }
tokio-util = { workspace = true }
futures = { workspace = true }
dashmap = { workspace = true }
crossbeam = { workspace = true }
tracing = { workspace = true }
serde = { workspace = true }
serde_json = { workspace = true }
chrono = { workspace = true }
thiserror = { workspace = true }
EOF

cat > crates/dronecan-monitor/src/lib.rs << 'EOF'
//! Real-time DroneCAN message monitoring with filtering and statistics

pub mod monitor;
pub mod filter;
pub mod stats;
pub mod stream;

pub use monitor::{Monitor, MonitorConfig};
pub use filter::{MessageFilter, FilterCriteria};
pub use stats::{MessageStats, NodeStats};
pub use stream::MessageStream;

use thiserror::Error;

#[derive(Error, Debug)]
pub enum MonitorError {
    #[error("Parser error: {0}")]
    Parser(#[from] dronecan_parser::ParseError),

    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("Stream closed")]
    StreamClosed,

    #[error("Configuration error: {0}")]
    ConfigError(String),
}

pub type MonitorResult<T> = Result<T, MonitorError>;
EOF

cat > crates/dronecan-monitor/src/monitor.rs << 'EOF'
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
EOF

cat > crates/dronecan-monitor/src/filter.rs << 'EOF'
//! Message filtering capabilities

use dronecan_core::{Message, MessageType};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

/// Filter criteria for messages
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FilterCriteria {
    pub node_ids: Option<HashSet<u8>>,
    pub message_types: Option<HashSet<MessageType>>,
    pub priority_min: Option<u8>,
    pub priority_max: Option<u8>,
}

impl Default for FilterCriteria {
    fn default() -> Self {
        Self {
            node_ids: None,
            message_types: None,
            priority_min: None,
            priority_max: None,
        }
    }
}

/// Message filter
pub struct MessageFilter {
    criteria: FilterCriteria,
    enabled: bool,
}

impl MessageFilter {
    pub fn new() -> Self {
        Self {
            criteria: FilterCriteria::default(),
            enabled: false,
        }
    }

    pub fn with_criteria(criteria: FilterCriteria) -> Self {
        Self {
            criteria,
            enabled: true,
        }
    }

    /// Check if message matches filter criteria
    pub fn matches(&self, message: &Message) -> bool {
        if !self.enabled {
            return true;
        }

        // Check node ID filter
        if let Some(ref node_ids) = self.criteria.node_ids {
            if !node_ids.contains(&message.source_node_id) {
                return false;
            }
        }

        // Check message type filter
        if let Some(ref types) = self.criteria.message_types {
            if !types.contains(&message.message_type) {
                return false;
            }
        }

        // Check priority range
        if let Some(min) = self.criteria.priority_min {
            if message.priority < min {
                return false;
            }
        }

        if let Some(max) = self.criteria.priority_max {
            if message.priority > max {
                return false;
            }
        }

        true
    }

    pub fn set_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
    }

    pub fn is_enabled(&self) -> bool {
        self.enabled
    }

    pub fn update_criteria(&mut self, criteria: FilterCriteria) {
        self.criteria = criteria;
        self.enabled = true;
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
    use bytes::Bytes;
    use chrono::Utc;

    #[test]
    fn test_filter_node_id() {
        let mut criteria = FilterCriteria::default();
        criteria.node_ids = Some([42, 43].iter().cloned().collect());

        let filter = MessageFilter::with_criteria(criteria);

        let message = Message {
            message_type: MessageType::NodeStatus,
            priority: 16,
            source_node_id: 42,
            destination_node_id: None,
            transfer_id: 0,
            payload: Bytes::new(),
            timestamp: Utc::now(),
        };

        assert!(filter.matches(&message));

        let message2 = Message {
            source_node_id: 99,
            ..message
        };

        assert!(!filter.matches(&message2));
    }
}
EOF

cat > crates/dronecan-monitor/src/stats.rs << 'EOF'
//! Message statistics collection

use dronecan_core::{Message, MessageType};
use dashmap::DashMap;
use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Instant;

/// Per-node statistics
#[derive(Debug, Clone)]
pub struct NodeStats {
    pub node_id: u8,
    pub message_count: u64,
    pub last_seen: Instant,
    pub message_types: HashMap<MessageType, u64>,
}

/// Overall message statistics
#[derive(Debug, Clone)]
pub struct MessageStats {
    total_messages: AtomicU64,
    node_stats: DashMap<u8, NodeStats>,
    type_counts: DashMap<MessageType, AtomicU64>,
    start_time: Instant,
}

impl MessageStats {
    pub fn new() -> Self {
        Self {
            total_messages: AtomicU64::new(0),
            node_stats: DashMap::new(),
            type_counts: DashMap::new(),
            start_time: Instant::now(),
        }
    }

    /// Record a new message
    pub fn record_message(&self, message: &Message) {
        // Increment total
        self.total_messages.fetch_add(1, Ordering::Relaxed);

        // Update type counts
        self.type_counts
            .entry(message.message_type)
            .or_insert_with(|| AtomicU64::new(0))
            .fetch_add(1, Ordering::Relaxed);

        // Update node stats
        let node_id = message.source_node_id;
        self.node_stats
            .entry(node_id)
            .and_modify(|stats| {
                stats.message_count += 1;
                stats.last_seen = Instant::now();
                *stats.message_types.entry(message.message_type).or_insert(0) += 1;
            })
            .or_insert_with(|| {
                let mut message_types = HashMap::new();
                message_types.insert(message.message_type, 1);
                NodeStats {
                    node_id,
                    message_count: 1,
                    last_seen: Instant::now(),
                    message_types,
                }
            });
    }

    /// Get total message count
    pub fn total_messages(&self) -> u64 {
        self.total_messages.load(Ordering::Relaxed)
    }

    /// Get messages per second
    pub fn messages_per_second(&self) -> f64 {
        let elapsed = self.start_time.elapsed().as_secs_f64();
        if elapsed > 0.0 {
            self.total_messages() as f64 / elapsed
        } else {
            0.0
        }
    }

    /// Get count for specific message type
    pub fn type_count(&self, msg_type: MessageType) -> u64 {
        self.type_counts
            .get(&msg_type)
            .map(|c| c.load(Ordering::Relaxed))
            .unwrap_or(0)
    }

    /// Get all message type counts
    pub fn type_counts(&self) -> HashMap<MessageType, u64> {
        self.type_counts
            .iter()
            .map(|entry| (*entry.key(), entry.value().load(Ordering::Relaxed)))
            .collect()
    }

    /// Get stats for specific node
    pub fn node_stats(&self, node_id: u8) -> Option<NodeStats> {
        self.node_stats.get(&node_id).map(|s| s.clone())
    }

    /// Get all active nodes
    pub fn active_nodes(&self) -> Vec<u8> {
        self.node_stats.iter().map(|entry| *entry.key()).collect()
    }

    /// Get node count
    pub fn node_count(&self) -> usize {
        self.node_stats.len()
    }
}

impl Default for MessageStats {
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
    fn test_stats_recording() {
        let stats = MessageStats::new();

        let message = Message {
            message_type: MessageType::NodeStatus,
            priority: 16,
            source_node_id: 42,
            destination_node_id: None,
            transfer_id: 0,
            payload: Bytes::new(),
            timestamp: Utc::now(),
        };

        stats.record_message(&message);
        assert_eq!(stats.total_messages(), 1);
        assert_eq!(stats.type_count(MessageType::NodeStatus), 1);
        assert_eq!(stats.active_nodes().len(), 1);
    }
}
EOF

cat > crates/dronecan-monitor/src/stream.rs << 'EOF'
//! Async message streaming

use crate::{Monitor, MonitorError, MonitorResult};
use dronecan_core::CanFrame;
use dronecan_parser::ParsedMessage;
use futures::Stream;
use std::pin::Pin;
use std::sync::Arc;
use std::task::{Context, Poll};
use tokio::sync::broadcast;

/// Async stream of parsed messages
pub struct MessageStream {
    monitor: Arc<Monitor>,
    receiver: broadcast::Receiver<ParsedMessage>,
}

impl MessageStream {
    pub fn new(monitor: Arc<Monitor>) -> Self {
        let receiver = monitor.subscribe();
        Self { monitor, receiver }
    }

    pub fn monitor(&self) -> &Arc<Monitor> {
        &self.monitor
    }
}

impl Stream for MessageStream {
    type Item = ParsedMessage;

    fn poll_next(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        match self.receiver.try_recv() {
            Ok(msg) => Poll::Ready(Some(msg)),
            Err(broadcast::error::TryRecvError::Empty) => {
                cx.waker().wake_by_ref();
                Poll::Pending
            }
            Err(_) => Poll::Ready(None),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::MonitorConfig;

    #[tokio::test]
    async fn test_stream_creation() {
        let config = MonitorConfig::default();
        let monitor = Arc::new(Monitor::new(config));
        let _stream = MessageStream::new(monitor);
    }
}
EOF

echo -e "${GREEN}dronecan-monitor created successfully${NC}"

# ============================================================================
# CRATE 4: dronecan-analyzer
# ============================================================================
echo -e "${GREEN}Creating dronecan-analyzer...${NC}"

cat > crates/dronecan-analyzer/Cargo.toml << 'EOF'
[package]
name = "dronecan-analyzer"
version.workspace = true
edition.workspace = true
authors.workspace = true
license.workspace = true
repository.workspace = true
description = "Advanced DroneCAN message analysis and diagnostics"

[dependencies]
dronecan-core = { path = "../dronecan-core" }
dronecan-parser = { path = "../dronecan-parser" }
dronecan-monitor = { path = "../dronecan-monitor" }
serde = { workspace = true }
serde_json = { workspace = true }
chrono = { workspace = true }
thiserror = { workspace = true }
EOF

cat > crates/dronecan-analyzer/src/lib.rs << 'EOF'
//! Advanced DroneCAN message analysis and diagnostics

pub mod analyzer;
pub mod diagnostics;
pub mod replay;
pub mod metrics;

pub use analyzer::{Analyzer, AnalysisResult};
pub use diagnostics::{DiagnosticReport, HealthCheck};
pub use replay::LogReplayer;
pub use metrics::{PerformanceMetrics, Benchmark};

use thiserror::Error;

#[derive(Error, Debug)]
pub enum AnalyzerError {
    #[error("Analysis error: {0}")]
    Analysis(String),

    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("Parse error: {0}")]
    Parse(String),
}

pub type AnalyzerResult<T> = Result<T, AnalyzerError>;
EOF

cat > crates/dronecan-analyzer/src/analyzer.rs << 'EOF'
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
EOF

cat > crates/dronecan-analyzer/src/diagnostics.rs << 'EOF'
//! Network diagnostics and health checking

use dronecan_core::MessageType;
use std::collections::HashMap;
use std::time::Duration;

/// Diagnostic report
#[derive(Debug, Clone)]
pub struct DiagnosticReport {
    pub timestamp: chrono::DateTime<chrono::Utc>,
    pub health_checks: Vec<HealthCheck>,
    pub node_health: HashMap<u8, NodeHealth>,
    pub recommendations: Vec<String>,
}

/// Health check result
#[derive(Debug, Clone)]
pub struct HealthCheck {
    pub name: String,
    pub passed: bool,
    pub message: String,
}

#[derive(Debug, Clone)]
pub struct NodeHealth {
    pub node_id: u8,
    pub is_responsive: bool,
    pub last_seen: Duration,
    pub message_rate: f64,
}

impl DiagnosticReport {
    pub fn new() -> Self {
        Self {
            timestamp: chrono::Utc::now(),
            health_checks: Vec::new(),
            node_health: HashMap::new(),
            recommendations: Vec::new(),
        }
    }

    pub fn add_check(&mut self, check: HealthCheck) {
        self.health_checks.push(check);
    }

    pub fn overall_health(&self) -> bool {
        self.health_checks.iter().all(|c| c.passed)
    }
}

impl Default for DiagnosticReport {
    fn default() -> Self {
        Self::new()
    }
}
EOF

cat > crates/dronecan-analyzer/src/replay.rs << 'EOF'
//! Log file replay functionality

use crate::{AnalyzerError, AnalyzerResult};
use dronecan_core::{CanFrame, FrameId};
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::Path;

/// Log file replayer
pub struct LogReplayer {
    frames: Vec<CanFrame>,
    position: usize,
}

impl LogReplayer {
    pub fn from_file<P: AsRef<Path>>(path: P) -> AnalyzerResult<Self> {
        let file = File::open(path)?;
        let reader = BufReader::new(file);
        
        let mut frames = Vec::new();
        
        for line in reader.lines() {
            let line = line?;
            if let Some(frame) = Self::parse_line(&line) {
                frames.push(frame);
            }
        }

        Ok(Self {
            frames,
            position: 0,
        })
    }

    fn parse_line(line: &str) -> Option<CanFrame> {
        // Simple CSV format: timestamp_us,frame_id,data
        let parts: Vec<&str> = line.split(',').collect();
        if parts.len() < 3 {
            return None;
        }

        let timestamp_us = parts[0].parse().ok()?;
        let frame_id_raw = u32::from_str_radix(parts[1].trim_start_matches("0x"), 16).ok()?;
        let frame_id = FrameId::new(frame_id_raw).ok()?;
        
        let data_str = parts[2].trim();
        let data: Vec<u8> = data_str
            .split(' ')
            .filter_map(|s| u8::from_str_radix(s, 16).ok())
            .collect();

        CanFrame::new(frame_id, data, timestamp_us).ok()
    }

    /// Get next frame
    pub fn next_frame(&mut self) -> Option<&CanFrame> {
        if self.position < self.frames.len() {
            let frame = &self.frames[self.position];
            self.position += 1;
            Some(frame)
        } else {
            None
        }
    }

    /// Reset replay to beginning
    pub fn reset(&mut self) {
        self.position = 0;
    }

    /// Get total frame count
    pub fn frame_count(&self) -> usize {
        self.frames.len()
    }
}
EOF

cat > crates/dronecan-analyzer/src/metrics.rs << 'EOF'
//! Performance metrics and benchmarking

use std::time::{Duration, Instant};

/// Performance metrics
#[derive(Debug, Clone)]
pub struct PerformanceMetrics {
    pub parse_time_ns: u64,
    pub messages_per_second: f64,
    pub memory_usage_bytes: usize,
}

/// Benchmark runner
pub struct Benchmark {
    start: Instant,
    iterations: u64,
}

impl Benchmark {
    pub fn new() -> Self {
        Self {
            start: Instant::now(),
            iterations: 0,
        }
    }

    pub fn iteration(&mut self) {
        self.iterations += 1;
    }

    pub fn results(&self) -> BenchmarkResults {
        let elapsed = self.start.elapsed();
        let iterations_per_sec = self.iterations as f64 / elapsed.as_secs_f64();
        
        BenchmarkResults {
            total_time: elapsed,
            iterations: self.iterations,
            iterations_per_second: iterations_per_sec,
        }
    }
}

impl Default for Benchmark {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone)]
pub struct BenchmarkResults {
    pub total_time: Duration,
    pub iterations: u64,
    pub iterations_per_second: f64,
}
EOF

echo -e "${GREEN}dronecan-analyzer created successfully${NC}"

echo -e "${BLUE}Monitor and Analyzer crates completed!${NC}"
