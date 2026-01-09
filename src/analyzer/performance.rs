//! Performance monitoring

use crate::protocol::Message;
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;
use std::time::{Duration, Instant};

const WINDOW_SIZE: usize = 1000;

/// Performance metrics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PerformanceMetrics {
    pub messages_per_second: f64,
    pub average_latency_us: f64,
    pub min_latency_us: f64,
    pub max_latency_us: f64,
    pub bytes_per_second: f64,
}

impl Default for PerformanceMetrics {
    fn default() -> Self {
        Self {
            messages_per_second: 0.0,
            average_latency_us: 0.0,
            min_latency_us: 0.0,
            max_latency_us: 0.0,
            bytes_per_second: 0.0,
        }
    }
}

/// Performance monitor
pub struct PerformanceMonitor {
    message_times: VecDeque<Instant>,
    latencies: VecDeque<Duration>,
    byte_counts: VecDeque<usize>,
    start_time: Instant,
}

impl PerformanceMonitor {
    pub fn new() -> Self {
        Self {
            message_times: VecDeque::with_capacity(WINDOW_SIZE),
            latencies: VecDeque::with_capacity(WINDOW_SIZE),
            byte_counts: VecDeque::with_capacity(WINDOW_SIZE),
            start_time: Instant::now(),
        }
    }

    pub fn record_message(&mut self, message: &Message) {
        let now = Instant::now();
        
        // Calculate latency (time since message timestamp)
        let latency = chrono::Utc::now()
            .signed_duration_since(message.timestamp)
            .to_std()
            .unwrap_or(Duration::from_secs(0));

        // Add to sliding windows
        self.message_times.push_back(now);
        self.latencies.push_back(latency);
        
        // Estimate message size (rough estimate)
        let byte_count = self.estimate_message_size(message);
        self.byte_counts.push_back(byte_count);

        // Keep only recent data
        if self.message_times.len() > WINDOW_SIZE {
            self.message_times.pop_front();
            self.latencies.pop_front();
            self.byte_counts.pop_front();
        }
    }

    fn estimate_message_size(&self, message: &Message) -> usize {
        // Rough estimate based on message type
        match &message.message_type {
            crate::protocol::MessageType::NodeStatus(_) => 7,
            crate::protocol::MessageType::GpsFix(_) => 50,
            crate::protocol::MessageType::ImuData(_) => 36,
            crate::protocol::MessageType::MagneticField(_) => 20,
            crate::protocol::MessageType::BarometricPressure(_) => 16,
            crate::protocol::MessageType::ActuatorCommand(_) => 6,
            crate::protocol::MessageType::EscStatus(_) => 21,
            crate::protocol::MessageType::RcInput(_) => 32,
            crate::protocol::MessageType::BatteryInfo(_) => 21,
            crate::protocol::MessageType::Unknown(u) => u.data.len(),
        }
    }

    pub fn get_metrics(&self) -> PerformanceMetrics {
        if self.message_times.is_empty() {
            return PerformanceMetrics::default();
        }

        // Calculate time window
        let oldest = *self.message_times.front().unwrap();
        let newest = *self.message_times.back().unwrap();
        let window_duration = newest.duration_since(oldest).as_secs_f64();

        // Messages per second
        let messages_per_second = if window_duration > 0.0 {
            self.message_times.len() as f64 / window_duration
        } else {
            0.0
        };

        // Latency statistics
        let latencies_us: Vec<f64> = self
            .latencies
            .iter()
            .map(|d| d.as_micros() as f64)
            .collect();
        
        let average_latency_us = if !latencies_us.is_empty() {
            latencies_us.iter().sum::<f64>() / latencies_us.len() as f64
        } else {
            0.0
        };
        
        let min_latency_us = latencies_us
            .iter()
            .cloned()
            .fold(f64::INFINITY, f64::min);
        
        let max_latency_us = latencies_us
            .iter()
            .cloned()
            .fold(f64::NEG_INFINITY, f64::max);

        // Bytes per second
        let total_bytes: usize = self.byte_counts.iter().sum();
        let bytes_per_second = if window_duration > 0.0 {
            total_bytes as f64 / window_duration
        } else {
            0.0
        };

        PerformanceMetrics {
            messages_per_second,
            average_latency_us,
            min_latency_us,
            max_latency_us,
            bytes_per_second,
        }
    }

    pub fn reset(&mut self) {
        self.message_times.clear();
        self.latencies.clear();
        self.byte_counts.clear();
        self.start_time = Instant::now();
    }
}

impl Default for PerformanceMonitor {
    fn default() -> Self {
        Self::new()
    }
}
