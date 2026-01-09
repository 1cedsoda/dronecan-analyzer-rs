//! DroneCAN message types and parsing

use super::{ProtocolError, Result, constants::message_types};
use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};

/// Message priority levels
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Priority {
    Exceptional = 0,
    Immediate = 1,
    Fast = 2,
    High = 3,
    Nominal = 4,
    Low = 5,
    Slow = 6,
    Optional = 7,
}

impl Priority {
    pub fn from_u8(value: u8) -> Self {
        match value {
            0 => Priority::Exceptional,
            1 => Priority::Immediate,
            2 => Priority::Fast,
            3 => Priority::High,
            4 => Priority::Nominal,
            5 => Priority::Low,
            6 => Priority::Slow,
            _ => Priority::Optional,
        }
    }
}

/// DroneCAN message types
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum MessageType {
    NodeStatus(NodeStatus),
    GpsFix(GpsMessage),
    ImuData(ImuMessage),
    MagneticField(MagneticFieldMessage),
    BarometricPressure(BarometricPressureMessage),
    ActuatorCommand(ActuatorCommand),
    EscStatus(EscStatus),
    RcInput(RcInput),
    BatteryInfo(BatteryInfo),
    Unknown(UnknownMessage),
}

impl MessageType {
    pub fn parse(type_id: u16, data: &[u8]) -> Result<Self> {
        match type_id {
            message_types::NODE_STATUS => Ok(MessageType::NodeStatus(NodeStatus::parse(data)?)),
            message_types::GPS_FIX | message_types::GPS_FIX2 => {
                Ok(MessageType::GpsFix(GpsMessage::parse(data)?))
            }
            message_types::IMU_DATA => Ok(MessageType::ImuData(ImuMessage::parse(data)?)),
            message_types::MAGNETIC_FIELD => {
                Ok(MessageType::MagneticField(MagneticFieldMessage::parse(data)?))
            }
            message_types::BAROMETRIC_PRESSURE => {
                Ok(MessageType::BarometricPressure(BarometricPressureMessage::parse(data)?))
            }
            message_types::ACTUATOR_COMMAND => {
                Ok(MessageType::ActuatorCommand(ActuatorCommand::parse(data)?))
            }
            message_types::ESC_STATUS => Ok(MessageType::EscStatus(EscStatus::parse(data)?)),
            message_types::RC_INPUT => Ok(MessageType::RcInput(RcInput::parse(data)?)),
            message_types::BATTERY_INFO => Ok(MessageType::BatteryInfo(BatteryInfo::parse(data)?)),
            _ => Ok(MessageType::Unknown(UnknownMessage {
                type_id,
                data: data.to_vec(),
            })),
        }
    }

    pub fn type_name(&self) -> &'static str {
        match self {
            MessageType::NodeStatus(_) => "NodeStatus",
            MessageType::GpsFix(_) => "GpsFix",
            MessageType::ImuData(_) => "ImuData",
            MessageType::MagneticField(_) => "MagneticField",
            MessageType::BarometricPressure(_) => "BarometricPressure",
            MessageType::ActuatorCommand(_) => "ActuatorCommand",
            MessageType::EscStatus(_) => "EscStatus",
            MessageType::RcInput(_) => "RcInput",
            MessageType::BatteryInfo(_) => "BatteryInfo",
            MessageType::Unknown(_) => "Unknown",
        }
    }
}

/// Complete DroneCAN message
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Message {
    pub priority: Priority,
    pub source_node_id: u8,
    pub message_type: MessageType,
    pub timestamp: DateTime<Utc>,
}

/// Node status message
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NodeStatus {
    pub uptime_sec: u32,
    pub health: u8,
    pub mode: u8,
    pub sub_mode: u8,
    pub vendor_specific_status_code: u16,
}

impl NodeStatus {
    pub fn parse(data: &[u8]) -> Result<Self> {
        if data.len() < 7 {
            return Err(ProtocolError::InvalidDataLength {
                expected: 7,
                actual: data.len(),
            });
        }

        Ok(Self {
            uptime_sec: u32::from_le_bytes([data[0], data[1], data[2], data[3]]),
            health: data[4] & 0x03,
            mode: (data[4] >> 2) & 0x07,
            sub_mode: data[5],
            vendor_specific_status_code: u16::from_le_bytes([data[5], data[6]]),
        })
    }

    pub fn health_str(&self) -> &'static str {
        match self.health {
            0 => "OK",
            1 => "WARNING",
            2 => "ERROR",
            3 => "CRITICAL",
            _ => "UNKNOWN",
        }
    }

    pub fn mode_str(&self) -> &'static str {
        match self.mode {
            0 => "OPERATIONAL",
            1 => "INITIALIZATION",
            2 => "MAINTENANCE",
            3 => "SOFTWARE_UPDATE",
            _ => "UNKNOWN",
        }
    }
}

/// GPS message
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GpsMessage {
    pub timestamp_usec: u64,
    pub latitude: f64,
    pub longitude: f64,
    pub altitude: f32,
    pub velocity: [f32; 3],
    pub hdop: f32,
    pub vdop: f32,
    pub satellites_visible: u8,
    pub fix_type: u8,
}

impl GpsMessage {
    pub fn parse(data: &[u8]) -> Result<Self> {
        if data.len() < 40 {
            return Err(ProtocolError::InvalidDataLength {
                expected: 40,
                actual: data.len(),
            });
        }

        Ok(Self {
            timestamp_usec: u64::from_le_bytes(data[0..8].try_into().unwrap()),
            latitude: f64::from_le_bytes(data[8..16].try_into().unwrap()),
            longitude: f64::from_le_bytes(data[16..24].try_into().unwrap()),
            altitude: f32::from_le_bytes(data[24..28].try_into().unwrap()),
            velocity: [
                f32::from_le_bytes(data[28..32].try_into().unwrap()),
                f32::from_le_bytes(data[32..36].try_into().unwrap()),
                f32::from_le_bytes(data[36..40].try_into().unwrap()),
            ],
            hdop: if data.len() > 40 {
                f32::from_le_bytes(data[40..44].try_into().unwrap())
            } else {
                0.0
            },
            vdop: if data.len() > 44 {
                f32::from_le_bytes(data[44..48].try_into().unwrap())
            } else {
                0.0
            },
            satellites_visible: if data.len() > 48 { data[48] } else { 0 },
            fix_type: if data.len() > 49 { data[49] } else { 0 },
        })
    }

    pub fn fix_type_str(&self) -> &'static str {
        match self.fix_type {
            0 => "NO_FIX",
            1 => "2D",
            2 => "3D",
            3 => "DGPS",
            4 => "RTK_FIXED",
            5 => "RTK_FLOAT",
            _ => "UNKNOWN",
        }
    }
}

/// IMU data message
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImuMessage {
    pub timestamp_usec: u64,
    pub acceleration: [f32; 3],
    pub angular_velocity: [f32; 3],
    pub temperature: f32,
}

impl ImuMessage {
    pub fn parse(data: &[u8]) -> Result<Self> {
        if data.len() < 36 {
            return Err(ProtocolError::InvalidDataLength {
                expected: 36,
                actual: data.len(),
            });
        }

        Ok(Self {
            timestamp_usec: u64::from_le_bytes(data[0..8].try_into().unwrap()),
            acceleration: [
                f32::from_le_bytes(data[8..12].try_into().unwrap()),
                f32::from_le_bytes(data[12..16].try_into().unwrap()),
                f32::from_le_bytes(data[16..20].try_into().unwrap()),
            ],
            angular_velocity: [
                f32::from_le_bytes(data[20..24].try_into().unwrap()),
                f32::from_le_bytes(data[24..28].try_into().unwrap()),
                f32::from_le_bytes(data[28..32].try_into().unwrap()),
            ],
            temperature: f32::from_le_bytes(data[32..36].try_into().unwrap()),
        })
    }
}

/// Magnetic field message
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MagneticFieldMessage {
    pub timestamp_usec: u64,
    pub magnetic_field: [f32; 3],
}

impl MagneticFieldMessage {
    pub fn parse(data: &[u8]) -> Result<Self> {
        if data.len() < 20 {
            return Err(ProtocolError::InvalidDataLength {
                expected: 20,
                actual: data.len(),
            });
        }

        Ok(Self {
            timestamp_usec: u64::from_le_bytes(data[0..8].try_into().unwrap()),
            magnetic_field: [
                f32::from_le_bytes(data[8..12].try_into().unwrap()),
                f32::from_le_bytes(data[12..16].try_into().unwrap()),
                f32::from_le_bytes(data[16..20].try_into().unwrap()),
            ],
        })
    }
}

/// Barometric pressure message
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BarometricPressureMessage {
    pub timestamp_usec: u64,
    pub pressure: f32,
    pub temperature: f32,
}

impl BarometricPressureMessage {
    pub fn parse(data: &[u8]) -> Result<Self> {
        if data.len() < 16 {
            return Err(ProtocolError::InvalidDataLength {
                expected: 16,
                actual: data.len(),
            });
        }

        Ok(Self {
            timestamp_usec: u64::from_le_bytes(data[0..8].try_into().unwrap()),
            pressure: f32::from_le_bytes(data[8..12].try_into().unwrap()),
            temperature: f32::from_le_bytes(data[12..16].try_into().unwrap()),
        })
    }
}

/// Actuator command message
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActuatorCommand {
    pub actuator_id: u8,
    pub command_type: u8,
    pub command_value: f32,
}

impl ActuatorCommand {
    pub fn parse(data: &[u8]) -> Result<Self> {
        if data.len() < 6 {
            return Err(ProtocolError::InvalidDataLength {
                expected: 6,
                actual: data.len(),
            });
        }

        Ok(Self {
            actuator_id: data[0],
            command_type: data[1],
            command_value: f32::from_le_bytes(data[2..6].try_into().unwrap()),
        })
    }
}

/// ESC status message
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EscStatus {
    pub error_count: u32,
    pub voltage: f32,
    pub current: f32,
    pub temperature: f32,
    pub rpm: i32,
    pub power_rating_pct: u8,
}

impl EscStatus {
    pub fn parse(data: &[u8]) -> Result<Self> {
        if data.len() < 21 {
            return Err(ProtocolError::InvalidDataLength {
                expected: 21,
                actual: data.len(),
            });
        }

        Ok(Self {
            error_count: u32::from_le_bytes(data[0..4].try_into().unwrap()),
            voltage: f32::from_le_bytes(data[4..8].try_into().unwrap()),
            current: f32::from_le_bytes(data[8..12].try_into().unwrap()),
            temperature: f32::from_le_bytes(data[12..16].try_into().unwrap()),
            rpm: i32::from_le_bytes(data[16..20].try_into().unwrap()),
            power_rating_pct: data[20],
        })
    }
}

/// RC input message
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RcInput {
    pub timestamp_usec: u64,
    pub channel_count: u8,
    pub channels: Vec<u16>,
}

impl RcInput {
    pub fn parse(data: &[u8]) -> Result<Self> {
        if data.len() < 9 {
            return Err(ProtocolError::InvalidDataLength {
                expected: 9,
                actual: data.len(),
            });
        }

        let timestamp_usec = u64::from_le_bytes(data[0..8].try_into().unwrap());
        let channel_count = data[8];
        let mut channels = Vec::new();

        for i in 0..channel_count as usize {
            let offset = 9 + (i * 2);
            if offset + 2 <= data.len() {
                channels.push(u16::from_le_bytes(
                    data[offset..offset + 2].try_into().unwrap(),
                ));
            }
        }

        Ok(Self {
            timestamp_usec,
            channel_count,
            channels,
        })
    }
}

/// Battery info message
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BatteryInfo {
    pub temperature: f32,
    pub voltage: f32,
    pub current: f32,
    pub remaining_capacity_wh: f32,
    pub full_charge_capacity_wh: f32,
    pub state_of_charge_pct: u8,
}

impl BatteryInfo {
    pub fn parse(data: &[u8]) -> Result<Self> {
        if data.len() < 21 {
            return Err(ProtocolError::InvalidDataLength {
                expected: 21,
                actual: data.len(),
            });
        }

        Ok(Self {
            temperature: f32::from_le_bytes(data[0..4].try_into().unwrap()),
            voltage: f32::from_le_bytes(data[4..8].try_into().unwrap()),
            current: f32::from_le_bytes(data[8..12].try_into().unwrap()),
            remaining_capacity_wh: f32::from_le_bytes(data[12..16].try_into().unwrap()),
            full_charge_capacity_wh: f32::from_le_bytes(data[16..20].try_into().unwrap()),
            state_of_charge_pct: data[20],
        })
    }
}

/// Unknown message type
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UnknownMessage {
    pub type_id: u16,
    pub data: Vec<u8>,
}
