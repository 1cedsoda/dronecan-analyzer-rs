//! DroneCAN message types and definitions

use crate::{Error, Result};
use serde::{Deserialize, Serialize};
use std::fmt;

/// Message priority levels (0 = highest, 31 = lowest)
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[repr(u8)]
pub enum Priority {
    Exceptional = 0,
    Immediate = 1,
    Fast = 2,
    High = 3,
    Normal = 4,
    Low = 5,
    Slow = 6,
    Optional = 7,
}

impl Priority {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Priority::Exceptional),
            1 => Some(Priority::Immediate),
            2 => Some(Priority::Fast),
            3 => Some(Priority::High),
            4 => Some(Priority::Normal),
            5 => Some(Priority::Low),
            6 => Some(Priority::Slow),
            7 => Some(Priority::Optional),
            _ => None,
        }
    }
}

/// DroneCAN message type
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum MessageType {
    /// Node status broadcast
    NodeStatus(NodeStatus),
    
    /// GPS Fix message
    GpsFix(GpsFix),
    
    /// IMU data
    RawImu(RawImu),
    
    /// Magnetometer data
    MagneticField(MagneticField),
    
    /// Actuator command
    ArrayCommand(ArrayCommand),
    
    /// ESC status
    EscStatus(EscStatus),
    
    /// Battery info
    BatteryInfo(BatteryInfo),
    
    /// Raw command
    RawCommand(RawCommand),
    
    /// Get node info request
    GetNodeInfoRequest,
    
    /// Get node info response
    GetNodeInfoResponse(NodeInfo),
    
    /// Unknown message type
    Unknown { type_id: u16, data: Vec<u8> },
}

impl MessageType {
    /// Get message type ID
    pub fn type_id(&self) -> u16 {
        match self {
            MessageType::NodeStatus(_) => 341,
            MessageType::GpsFix(_) => 1060,
            MessageType::RawImu(_) => 1100,
            MessageType::MagneticField(_) => 1101,
            MessageType::ArrayCommand(_) => 1010,
            MessageType::EscStatus(_) => 1034,
            MessageType::BatteryInfo(_) => 1092,
            MessageType::RawCommand(_) => 1030,
            MessageType::GetNodeInfoRequest => 1,
            MessageType::GetNodeInfoResponse(_) => 1,
            MessageType::Unknown { type_id, .. } => *type_id,
        }
    }
    
    /// Get human-readable message name
    pub fn name(&self) -> &'static str {
        match self {
            MessageType::NodeStatus(_) => "NodeStatus",
            MessageType::GpsFix(_) => "GpsFix",
            MessageType::RawImu(_) => "RawImu",
            MessageType::MagneticField(_) => "MagneticField",
            MessageType::ArrayCommand(_) => "ArrayCommand",
            MessageType::EscStatus(_) => "EscStatus",
            MessageType::BatteryInfo(_) => "BatteryInfo",
            MessageType::RawCommand(_) => "RawCommand",
            MessageType::GetNodeInfoRequest => "GetNodeInfoRequest",
            MessageType::GetNodeInfoResponse(_) => "GetNodeInfoResponse",
            MessageType::Unknown { .. } => "Unknown",
        }
    }
}

/// DroneCAN message container
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Message {
    pub priority: Priority,
    pub source_node_id: u8,
    pub message_type: MessageType,
    pub transfer_id: u8,
    #[serde(with = "chrono::serde::ts_microseconds")]
    pub timestamp: chrono::DateTime<chrono::Utc>,
}

impl Message {
    pub fn new(
        priority: Priority,
        source_node_id: u8,
        message_type: MessageType,
        transfer_id: u8,
    ) -> Self {
        Self {
            priority,
            source_node_id,
            message_type,
            transfer_id,
            timestamp: chrono::Utc::now(),
        }
    }
}

/// Node status message (uavcan.protocol.NodeStatus)
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct NodeStatus {
    pub uptime_sec: u32,
    pub health: Health,
    pub mode: Mode,
    pub sub_mode: u8,
    pub vendor_specific_status_code: u16,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[repr(u8)]
pub enum Health {
    Ok = 0,
    Warning = 1,
    Error = 2,
    Critical = 3,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[repr(u8)]
pub enum Mode {
    Operational = 0,
    Initialization = 1,
    Maintenance = 2,
    SoftwareUpdate = 3,
    Offline = 7,
}

/// GPS Fix message
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GpsFix {
    pub timestamp_usec: u64,
    pub latitude_deg: f64,
    pub longitude_deg: f64,
    pub altitude_msl_m: f32,
    pub altitude_ellipsoid_m: f32,
    pub velocity_ned: [f32; 3],
    pub sats_used: u8,
    pub status: GpsStatus,
    pub hdop: f32,
    pub vdop: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[repr(u8)]
pub enum GpsStatus {
    NoFix = 0,
    TimeOnly = 1,
    Fix2D = 2,
    Fix3D = 3,
}

/// Raw IMU data
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RawImu {
    pub timestamp_usec: u64,
    pub integration_interval_usec: u32,
    pub accelerometer: [f32; 3],
    pub gyroscope: [f32; 3],
    pub covariance: Option<Vec<f32>>,
}

/// Magnetic field measurement
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MagneticField {
    pub timestamp_usec: u64,
    pub magnetic_field: [f32; 3],
    pub covariance: Option<Vec<f32>>,
}

/// Array command (for servos, motors, etc.)
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ArrayCommand {
    pub commands: Vec<f32>,
}

/// ESC status
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EscStatus {
    pub esc_index: u8,
    pub rpm: u32,
    pub voltage: f32,
    pub current: f32,
    pub temperature: f32,
    pub power_rating_pct: u8,
    pub error_count: u32,
}

/// Battery information
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BatteryInfo {
    pub voltage: f32,
    pub current: f32,
    pub temperature: f32,
    pub state_of_charge_pct: f32,
    pub state_of_health_pct: f32,
    pub full_charge_capacity_wh: f32,
    pub remaining_capacity_wh: f32,
}

/// Raw command
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RawCommand {
    pub cmd: Vec<i16>,
}

/// Node info response
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct NodeInfo {
    pub status: NodeStatus,
    pub software_version: SoftwareVersion,
    pub hardware_version: HardwareVersion,
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SoftwareVersion {
    pub major: u8,
    pub minor: u8,
    pub optional_field_flags: u8,
    pub vcs_commit: u32,
    pub image_crc: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HardwareVersion {
    pub major: u8,
    pub minor: u8,
    pub unique_id: Vec<u8>,
    pub certificate_of_authenticity: Vec<u8>,
}

impl fmt::Display for Message {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "[{:?}] Node {} - {} (TID: {})",
            self.priority,
            self.source_node_id,
            self.message_type.name(),
            self.transfer_id
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_priority_ordering() {
        assert!(Priority::Exceptional < Priority::Normal);
        assert!(Priority::Normal < Priority::Optional);
    }

    #[test]
    fn test_message_type_id() {
        let msg_type = MessageType::NodeStatus(NodeStatus {
            uptime_sec: 100,
            health: Health::Ok,
            mode: Mode::Operational,
            sub_mode: 0,
            vendor_specific_status_code: 0,
        });
        assert_eq!(msg_type.type_id(), 341);
    }
}
