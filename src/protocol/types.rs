//! Common types used throughout the protocol

use serde::{Deserialize, Serialize};

/// Node health status
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum NodeHealth {
    Ok = 0,
    Warning = 1,
    Error = 2,
    Critical = 3,
}

/// Node operational mode
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum NodeMode {
    Operational = 0,
    Initialization = 1,
    Maintenance = 2,
    SoftwareUpdate = 3,
}

/// GPS fix type
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum GpsFixType {
    NoFix = 0,
    Fix2D = 1,
    Fix3D = 2,
    Dgps = 3,
    RtkFixed = 4,
    RtkFloat = 5,
}
