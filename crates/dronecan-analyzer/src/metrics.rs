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
