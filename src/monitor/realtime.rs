//! Real-time monitoring implementation

use super::{MessageMonitor, MonitorConfig};
use crate::analyzer::{MessageAnalyzer, performance::PerformanceMetrics};
use crate::monitor::display::{format_message, format_statistics};
use crate::protocol::Message;
use std::io::{self, Write};
use std::sync::Arc;
use tokio::sync::mpsc;
use tokio::time::{interval, Duration};
use tracing::info;

/// Real-time monitor
pub struct RealtimeMonitor {
    monitor: MessageMonitor,
}

impl RealtimeMonitor {
    pub fn new(config: MonitorConfig) -> Self {
        Self {
            monitor: MessageMonitor::new(config),
        }
    }

    /// Start monitoring
    pub async fn run(
        &self,
        mut receiver: mpsc::Receiver<Message>,
    ) -> io::Result<()> {
        let mut update_interval = interval(self.monitor.config.update_interval);
        
        loop {
            tokio::select! {
                Some(message) = receiver.recv() => {
                    self.monitor.analyzer.analyze(&message);
                    self.print_message(&message);
                }
                _ = update_interval.tick() => {
                    self.print_statistics();
                }
            }
        }
    }

    fn print_message(&self, message: &Message) {
        let formatted = format_message(message, self.monitor.config.display_mode);
        println!("{}", formatted);
        let _ = io::stdout().flush();
    }

    fn print_statistics(&self) {
        let stats = self.monitor.analyzer.get_statistics();
        let perf = self.monitor.analyzer.get_performance();
        
        // Clear screen (optional)
        // print!("\x1B[2J\x1B[1;1H");
        
        let formatted = format_statistics(&stats, &perf);
        println!("{}", formatted);
        let _ = io::stdout().flush();
    }

    pub fn analyzer(&self) -> &MessageAnalyzer {
        self.monitor.analyzer()
    }
}
