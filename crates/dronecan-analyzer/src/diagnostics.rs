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
