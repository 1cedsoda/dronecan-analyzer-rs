//! DroneCAN log file analyzer
//!
//! Provides batch analysis capabilities for recorded DroneCAN data.

use dronecan_core::*;
use dronecan_monitor::Statistics;
use std::path::Path;
use tokio::fs::File;
use tokio::io::{AsyncBufReadExt, BufReader};

pub mod replay;
pub mod report;

pub use replay::Replayer;
pub use report::AnalysisReport;

/// Analyzer for DroneCAN log files
pub struct Analyzer {
    stats: Statistics,
}

impl Analyzer {
    pub fn new() -> Self {
        Self {
            stats: Statistics::new(),
        }
    }
    
    /// Analyze a log file
    pub async fn analyze_file<P: AsRef<Path>>(&mut self, path: P) -> Result<AnalysisReport> {
        let file = File::open(path).await?;
        let reader = BufReader::new(file);
        let mut lines = reader.lines();
        
        let mut messages = Vec::new();
        
        while let Some(line) = lines.next_line().await? {
            if let Ok(message) = serde_json::from_str::<message::Message>(&line) {
                self.stats.record_message(&message);
                messages.push(message);
            }
        }
        
        Ok(AnalysisReport::from_messages_and_stats(messages, &self.stats))
    }
    
    /// Get current statistics
    pub fn statistics(&self) -> &Statistics {
        &self.stats
    }
}

impl Default for Analyzer {
    fn default() -> Self {
        Self::new()
    }
}
