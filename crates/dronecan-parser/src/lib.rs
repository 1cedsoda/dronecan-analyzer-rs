//! DroneCAN message parser implementation
//!
//! Provides zero-copy parsing of DroneCAN messages from wire format.

use bytes::{Buf, Bytes};
use dronecan_core::*;
use message::*;
use thiserror::Error;
use tracing::{debug, warn};

#[derive(Error, Debug)]
pub enum ParseError {
    #[error("Insufficient data: expected at least {expected} bytes, got {actual}")]
    InsufficientData { expected: usize, actual: usize },
    
    #[error("Invalid message format: {0}")]
    InvalidFormat(String),
    
    #[error("Unsupported message type: {0}")]
    UnsupportedType(u16),
    
    #[error("Core error: {0}")]
    CoreError(#[from] dronecan_core::Error),
}

pub type Result<T> = std::result::Result<T, ParseError>;

/// Main parser for DroneCAN messages
pub struct Parser {
    assembler: transfer::TransferAssembler,
}

impl Parser {
    pub fn new() -> Self {
        Self {
            assembler: transfer::TransferAssembler::new(),
        }
    }
    
    /// Parse a CAN frame into a DroneCAN message
    pub fn parse_frame(&mut self, frame: &CanFrame) -> Result<Option<Message>> {
        debug!(
            "Parsing frame: ID={}, len={}",
            frame.id.as_u32(),
            frame.data.len()
        );
        
        // Assemble multi-frame transfers
        let transfer = match self.assembler.process_frame(frame)? {
            Some(t) => t,
            None => return Ok(None), // Incomplete transfer
        };
        
        if !transfer.is_complete {
            return Ok(None);
        }
        
        let payload = transfer.payload()?;
        
        // Parse message based on type ID
        let type_id = frame.id.message_type_id();
        let message_type = self.parse_message_type(type_id, &payload)?;
        
        let priority = Priority::from_u8(frame.id.priority())
            .unwrap_or(Priority::Normal);
        
        Ok(Some(Message {
            priority,
            source_node_id: frame.id.source_node_id(),
            message_type,
            transfer_id: transfer.transfer_id,
            timestamp: frame.timestamp,
        }))
    }
    
    /// Parse message type from payload
    fn parse_message_type(&self, type_id: u16, payload: &Bytes) -> Result<MessageType> {
        let mut data = payload.clone();
        
        match type_id {
            341 => self.parse_node_status(&mut data),
            1060 => self.parse_gps_fix(&mut data),
            1100 => self.parse_raw_imu(&mut data),
            1101 => self.parse_magnetic_field(&mut data),
            1010 => self.parse_array_command(&mut data),
            1034 => self.parse_esc_status(&mut data),
            1092 => self.parse_battery_info(&mut data),
            1030 => self.parse_raw_command(&mut data),
            _ => {
                warn!("Unknown message type: {}", type_id);
                Ok(MessageType::Unknown {
                    type_id,
                    data: data.to_vec(),
                })
            }
        }
    }
    
    fn parse_node_status(&self, data: &mut Bytes) -> Result<MessageType> {
        if data.remaining() < 7 {
            return Err(ParseError::InsufficientData {
                expected: 7,
                actual: data.remaining(),
            });
        }
        
        let uptime_sec = data.get_u32_le();
        let health_byte = data.get_u8();
        let mode_byte = data.get_u8();
        let sub_mode = data.get_u8();
        let vendor_specific_status_code = data.get_u16_le();
        
        let health = match health_byte & 0x03 {
            0 => Health::Ok,
            1 => Health::Warning,
            2 => Health::Error,
            3 => Health::Critical,
            _ => Health::Ok,
        };
        
        let mode = match (mode_byte >> 2) & 0x07 {
            0 => Mode::Operational,
            1 => Mode::Initialization,
            2 => Mode::Maintenance,
            3 => Mode::SoftwareUpdate,
            7 => Mode::Offline,
            _ => Mode::Operational,
        };
        
        Ok(MessageType::NodeStatus(NodeStatus {
            uptime_sec,
            health,
            mode,
            sub_mode,
            vendor_specific_status_code,
        }))
    }
    
    fn parse_gps_fix(&self, data: &mut Bytes) -> Result<MessageType> {
        if data.remaining() < 45 {
            return Err(ParseError::InsufficientData {
                expected: 45,
                actual: data.remaining(),
            });
        }
        
        let timestamp_usec = data.get_u64_le();
        let latitude_deg = data.get_f64_le();
        let longitude_deg = data.get_f64_le();
        let altitude_msl_m = data.get_f32_le();
        let altitude_ellipsoid_m = data.get_f32_le();
        
        let velocity_ned = [
            data.get_f32_le(),
            data.get_f32_le(),
            data.get_f32_le(),
        ];
        
        let sats_used = data.get_u8();
        let status_byte = data.get_u8();
        let hdop = data.get_f32_le();
        let vdop = data.get_f32_le();
        
        let status = match status_byte & 0x03 {
            0 => GpsStatus::NoFix,
            1 => GpsStatus::TimeOnly,
            2 => GpsStatus::Fix2D,
            3 => GpsStatus::Fix3D,
            _ => GpsStatus::NoFix,
        };
        
        Ok(MessageType::GpsFix(GpsFix {
            timestamp_usec,
            latitude_deg,
            longitude_deg,
            altitude_msl_m,
            altitude_ellipsoid_m,
            velocity_ned,
            sats_used,
            status,
            hdop,
            vdop,
        }))
    }
    
    fn parse_raw_imu(&self, data: &mut Bytes) -> Result<MessageType> {
        if data.remaining() < 36 {
            return Err(ParseError::InsufficientData {
                expected: 36,
                actual: data.remaining(),
            });
        }
        
        let timestamp_usec = data.get_u64_le();
        let integration_interval_usec = data.get_u32_le();
        
        let accelerometer = [
            data.get_f32_le(),
            data.get_f32_le(),
            data.get_f32_le(),
        ];
        
        let gyroscope = [
            data.get_f32_le(),
            data.get_f32_le(),
            data.get_f32_le(),
        ];
        
        Ok(MessageType::RawImu(RawImu {
            timestamp_usec,
            integration_interval_usec,
            accelerometer,
            gyroscope,
            covariance: None,
        }))
    }
    
    fn parse_magnetic_field(&self, data: &mut Bytes) -> Result<MessageType> {
        if data.remaining() < 20 {
            return Err(ParseError::InsufficientData {
                expected: 20,
                actual: data.remaining(),
            });
        }
        
        let timestamp_usec = data.get_u64_le();
        let magnetic_field = [
            data.get_f32_le(),
            data.get_f32_le(),
            data.get_f32_le(),
        ];
        
        Ok(MessageType::MagneticField(MagneticField {
            timestamp_usec,
            magnetic_field,
            covariance: None,
        }))
    }
    
    fn parse_array_command(&self, data: &mut Bytes) -> Result<MessageType> {
        let mut commands = Vec::new();
        while data.remaining() >= 4 {
            commands.push(data.get_f32_le());
        }
        
        Ok(MessageType::ArrayCommand(ArrayCommand { commands }))
    }
    
    fn parse_esc_status(&self, data: &mut Bytes) -> Result<MessageType> {
        if data.remaining() < 22 {
            return Err(ParseError::InsufficientData {
                expected: 22,
                actual: data.remaining(),
            });
        }
        
        let esc_index = data.get_u8();
        let rpm = data.get_u32_le();
        let voltage = data.get_f32_le();
        let current = data.get_f32_le();
        let temperature = data.get_f32_le();
        let power_rating_pct = data.get_u8();
        let error_count = data.get_u32_le();
        
        Ok(MessageType::EscStatus(EscStatus {
            esc_index,
            rpm,
            voltage,
            current,
            temperature,
            power_rating_pct,
            error_count,
        }))
    }
    
    fn parse_battery_info(&self, data: &mut Bytes) -> Result<MessageType> {
        if data.remaining() < 28 {
            return Err(ParseError::InsufficientData {
                expected: 28,
                actual: data.remaining(),
            });
        }
        
        let voltage = data.get_f32_le();
        let current = data.get_f32_le();
        let temperature = data.get_f32_le();
        let state_of_charge_pct = data.get_f32_le();
        let state_of_health_pct = data.get_f32_le();
        let full_charge_capacity_wh = data.get_f32_le();
        let remaining_capacity_wh = data.get_f32_le();
        
        Ok(MessageType::BatteryInfo(BatteryInfo {
            voltage,
            current,
            temperature,
            state_of_charge_pct,
            state_of_health_pct,
            full_charge_capacity_wh,
            remaining_capacity_wh,
        }))
    }
    
    fn parse_raw_command(&self, data: &mut Bytes) -> Result<MessageType> {
        let mut cmd = Vec::new();
        while data.remaining() >= 2 {
            cmd.push(data.get_i16_le());
        }
        
        Ok(MessageType::RawCommand(RawCommand { cmd }))
    }
}

impl Default for Parser {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_node_status() {
        let parser = Parser::new();
        let mut data = Bytes::from(vec![
            0x64, 0x00, 0x00, 0x00, // uptime_sec = 100
            0x00, // health = Ok
            0x00, // mode = Operational
            0x00, // sub_mode = 0
            0x00, 0x00, // vendor_specific_status_code = 0
        ]);
        
        let result = parser.parse_node_status(&mut data);
        assert!(result.is_ok());
        
        if let MessageType::NodeStatus(status) = result.unwrap() {
            assert_eq!(status.uptime_sec, 100);
            assert_eq!(status.health, Health::Ok);
            assert_eq!(status.mode, Mode::Operational);
        } else {
            panic!("Wrong message type");
        }
    }
}
