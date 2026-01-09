#!/bin/bash
set -e

# Colors for output
GREEN='\033[0;32m'
BLUE='\033[0;34m'
NC='\033[0m'

echo -e "${BLUE}Generating DroneCAN Analyzer project...${NC}"

# ============================================================================
# CRATE 1: dronecan-core
# ============================================================================
echo -e "${GREEN}Creating dronecan-core...${NC}"

cat > crates/dronecan-core/Cargo.toml << 'EOF'
[package]
name = "dronecan-core"
version.workspace = true
edition.workspace = true
authors.workspace = true
license.workspace = true
repository.workspace = true
description = "Core DroneCAN protocol implementation"

[dependencies]
serde = { workspace = true }
serde_json = { workspace = true }
thiserror = { workspace = true }
bytes = { workspace = true }
chrono = { workspace = true }

[dev-dependencies]
criterion = { workspace = true }

[[bench]]
name = "message_parsing"
harness = false
EOF

cat > crates/dronecan-core/src/lib.rs << 'EOF'
//! # DroneCAN Core
//!
//! Core protocol implementation for DroneCAN (previously known as UAVCAN v0).
//! Provides zero-copy parsing, message types, and protocol primitives.

pub mod error;
pub mod message;
pub mod frame;
pub mod transfer;
pub mod types;

pub use error::{Error, Result};
pub use message::{Message, MessageType, Priority};
pub use frame::{CanFrame, FrameId};
pub use transfer::Transfer;

/// DroneCAN protocol constants
pub mod constants {
    /// Maximum CAN frame data length
    pub const MAX_CAN_FRAME_DATA_LENGTH: usize = 8;
    
    /// Maximum transfer payload length
    pub const MAX_TRANSFER_PAYLOAD_LENGTH: usize = 4096;
    
    /// Anonymous message node ID
    pub const ANONYMOUS_NODE_ID: u8 = 0;
    
    /// Broadcast node ID
    pub const BROADCAST_NODE_ID: u8 = 0;
    
    /// Maximum node ID
    pub const MAX_NODE_ID: u8 = 127;
    
    /// CRC-16-CCITT polynomial
    pub const CRC16_CCITT_POLY: u16 = 0x1021;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_constants() {
        assert_eq!(constants::MAX_CAN_FRAME_DATA_LENGTH, 8);
        assert_eq!(constants::MAX_NODE_ID, 127);
    }
}
EOF

cat > crates/dronecan-core/src/error.rs << 'EOF'
//! Error types for DroneCAN operations

use thiserror::Error;

/// Result type for DroneCAN operations
pub type Result<T> = std::result::Result<T, Error>;

/// DroneCAN error types
#[derive(Error, Debug, Clone)]
pub enum Error {
    #[error("Invalid frame ID: {0}")]
    InvalidFrameId(u32),

    #[error("Invalid node ID: {0}")]
    InvalidNodeId(u8),

    #[error("Invalid data type ID: {0}")]
    InvalidDataTypeId(u16),

    #[error("Invalid priority: {0}")]
    InvalidPriority(u8),

    #[error("Invalid transfer: {0}")]
    InvalidTransfer(String),

    #[error("Parse error: {0}")]
    ParseError(String),

    #[error("Buffer overflow: attempted to write {attempted} bytes, capacity {capacity}")]
    BufferOverflow { attempted: usize, capacity: usize },

    #[error("Incomplete transfer")]
    IncompleteTransfer,

    #[error("Transfer timeout")]
    TransferTimeout,

    #[error("CRC mismatch: expected {expected:04x}, got {actual:04x}")]
    CrcMismatch { expected: u16, actual: u16 },

    #[error("IO error: {0}")]
    Io(String),

    #[error("Unknown message type: {0}")]
    UnknownMessageType(u16),
}
EOF

cat > crates/dronecan-core/src/frame.rs << 'EOF'
//! CAN frame representation and parsing

use crate::{Error, Result};
use bytes::Bytes;
use serde::{Deserialize, Serialize};

/// CAN frame identifier with DroneCAN fields
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct FrameId {
    raw: u32,
}

impl FrameId {
    pub fn new(raw_id: u32) -> Result<Self> {
        if raw_id > 0x1FFFFFFF {
            return Err(Error::InvalidFrameId(raw_id));
        }
        Ok(Self { raw: raw_id })
    }

    pub fn raw(&self) -> u32 {
        self.raw
    }

    pub fn priority(&self) -> u8 {
        ((self.raw >> 24) & 0x1F) as u8
    }

    pub fn data_type_id(&self) -> u16 {
        if self.is_service() {
            ((self.raw >> 16) & 0xFF) as u16
        } else {
            ((self.raw >> 8) & 0xFFFF) as u16
        }
    }

    pub fn source_node_id(&self) -> u8 {
        (self.raw & 0x7F) as u8
    }

    pub fn destination_node_id(&self) -> Option<u8> {
        if self.is_service() {
            Some(((self.raw >> 8) & 0x7F) as u8)
        } else {
            None
        }
    }

    pub fn is_service(&self) -> bool {
        (self.raw & 0x80) != 0
    }

    pub fn is_message(&self) -> bool {
        !self.is_service()
    }

    pub fn is_request(&self) -> bool {
        self.is_service() && ((self.raw >> 15) & 1) == 0
    }

    pub fn message(priority: u8, data_type_id: u16, source_node_id: u8) -> Result<Self> {
        if priority > 31 {
            return Err(Error::InvalidPriority(priority));
        }
        if source_node_id > 127 {
            return Err(Error::InvalidNodeId(source_node_id));
        }

        let raw = ((priority as u32) << 24)
            | ((data_type_id as u32) << 8)
            | (source_node_id as u32);

        Ok(Self { raw })
    }

    pub fn service(
        priority: u8,
        data_type_id: u8,
        is_request: bool,
        destination_node_id: u8,
        source_node_id: u8,
    ) -> Result<Self> {
        if priority > 31 {
            return Err(Error::InvalidPriority(priority));
        }
        if source_node_id > 127 || destination_node_id > 127 {
            return Err(Error::InvalidNodeId(source_node_id.max(destination_node_id)));
        }

        let raw = ((priority as u32) << 24)
            | ((data_type_id as u32) << 16)
            | ((!is_request as u32) << 15)
            | ((destination_node_id as u32) << 8)
            | 0x80
            | (source_node_id as u32);

        Ok(Self { raw })
    }
}

/// CAN frame with data payload
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CanFrame {
    pub id: FrameId,
    pub data: Bytes,
    pub timestamp_us: u64,
}

impl CanFrame {
    pub fn new(id: FrameId, data: impl Into<Bytes>, timestamp_us: u64) -> Result<Self> {
        let data = data.into();
        if data.len() > crate::constants::MAX_CAN_FRAME_DATA_LENGTH {
            return Err(Error::BufferOverflow {
                attempted: data.len(),
                capacity: crate::constants::MAX_CAN_FRAME_DATA_LENGTH,
            });
        }

        Ok(Self {
            id,
            data,
            timestamp_us,
        })
    }

    pub fn transfer_id(&self) -> u8 {
        if let Some(&last_byte) = self.data.last() {
            last_byte & 0x1F
        } else {
            0
        }
    }

    pub fn is_start_of_transfer(&self) -> bool {
        if let Some(&last_byte) = self.data.last() {
            (last_byte & 0x80) != 0
        } else {
            false
        }
    }

    pub fn is_end_of_transfer(&self) -> bool {
        if let Some(&last_byte) = self.data.last() {
            (last_byte & 0x40) != 0
        } else {
            false
        }
    }

    pub fn toggle_bit(&self) -> bool {
        if let Some(&last_byte) = self.data.last() {
            (last_byte & 0x20) != 0
        } else {
            false
        }
    }

    pub fn payload(&self) -> &[u8] {
        if self.data.is_empty() {
            &[]
        } else {
            &self.data[..self.data.len() - 1]
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_frame_id_message() {
        let frame_id = FrameId::message(5, 341, 42).unwrap();
        assert_eq!(frame_id.priority(), 5);
        assert_eq!(frame_id.data_type_id(), 341);
        assert_eq!(frame_id.source_node_id(), 42);
        assert!(frame_id.is_message());
        assert!(!frame_id.is_service());
    }

    #[test]
    fn test_frame_id_service() {
        let frame_id = FrameId::service(3, 5, true, 10, 42).unwrap();
        assert_eq!(frame_id.priority(), 3);
        assert_eq!(frame_id.data_type_id(), 5);
        assert_eq!(frame_id.source_node_id(), 42);
        assert_eq!(frame_id.destination_node_id(), Some(10));
        assert!(frame_id.is_service());
        assert!(frame_id.is_request());
    }
}
EOF

cat > crates/dronecan-core/src/message.rs << 'EOF'
//! DroneCAN message types and definitions

use crate::{Error, Result};
use bytes::Bytes;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// Message priority levels
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[repr(u8)]
pub enum Priority {
    Highest = 0,
    High = 8,
    Medium = 16,
    Low = 24,
    Lowest = 31,
}

impl Priority {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Priority::Highest),
            8 => Some(Priority::High),
            16 => Some(Priority::Medium),
            24 => Some(Priority::Low),
            31 => Some(Priority::Lowest),
            _ => None,
        }
    }

    pub fn as_u8(&self) -> u8 {
        *self as u8
    }
}

/// DroneCAN message types
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MessageType {
    NodeStatus,
    GlobalTimeSync,
    GetNodeInfo,
    BeginFirmwareUpdate,
    GetTransportStats,
    GetDataTypeInfo,
    ExecuteOpcode,
    Panic,
    RestartNode,
    RawCommand,
    ArrayCommand,
    GnssFixType,
    GnssStatus,
    GnssAuxiliary,
    Fix2,
    Magnetometer,
    Accelerometer,
    Gyroscope,
    Barometer,
    Temperature,
    Humidity,
    Flow,
    RangeSensor,
    ImuData,
    ActuatorStatus,
    ActuatorArrayCommand,
    ESCStatus,
    Unknown(u16),
}

impl MessageType {
    pub fn from_data_type_id(id: u16) -> Self {
        match id {
            341 => MessageType::NodeStatus,
            4 => MessageType::GlobalTimeSync,
            1 => MessageType::GetNodeInfo,
            40 => MessageType::BeginFirmwareUpdate,
            3 => MessageType::GetTransportStats,
            2 => MessageType::GetDataTypeInfo,
            5 => MessageType::ExecuteOpcode,
            6 => MessageType::Panic,
            7 => MessageType::RestartNode,
            1030 => MessageType::RawCommand,
            1031 => MessageType::ArrayCommand,
            1060 => MessageType::GnssFixType,
            1061 => MessageType::GnssStatus,
            1062 => MessageType::GnssAuxiliary,
            1063 => MessageType::Fix2,
            1000 => MessageType::Magnetometer,
            1001 => MessageType::Accelerometer,
            1002 => MessageType::Gyroscope,
            1003 => MessageType::Barometer,
            1004 => MessageType::Temperature,
            1005 => MessageType::Humidity,
            1006 => MessageType::Flow,
            1007 => MessageType::RangeSensor,
            1100 => MessageType::ImuData,
            1010 => MessageType::ActuatorStatus,
            1011 => MessageType::ActuatorArrayCommand,
            1034 => MessageType::ESCStatus,
            _ => MessageType::Unknown(id),
        }
    }

    pub fn to_data_type_id(&self) -> u16 {
        match self {
            MessageType::NodeStatus => 341,
            MessageType::GlobalTimeSync => 4,
            MessageType::GetNodeInfo => 1,
            MessageType::BeginFirmwareUpdate => 40,
            MessageType::GetTransportStats => 3,
            MessageType::GetDataTypeInfo => 2,
            MessageType::ExecuteOpcode => 5,
            MessageType::Panic => 6,
            MessageType::RestartNode => 7,
            MessageType::RawCommand => 1030,
            MessageType::ArrayCommand => 1031,
            MessageType::GnssFixType => 1060,
            MessageType::GnssStatus => 1061,
            MessageType::GnssAuxiliary => 1062,
            MessageType::Fix2 => 1063,
            MessageType::Magnetometer => 1000,
            MessageType::Accelerometer => 1001,
            MessageType::Gyroscope => 1002,
            MessageType::Barometer => 1003,
            MessageType::Temperature => 1004,
            MessageType::Humidity => 1005,
            MessageType::Flow => 1006,
            MessageType::RangeSensor => 1007,
            MessageType::ImuData => 1100,
            MessageType::ActuatorStatus => 1010,
            MessageType::ActuatorArrayCommand => 1011,
            MessageType::ESCStatus => 1034,
            MessageType::Unknown(id) => *id,
        }
    }

    pub fn name(&self) -> &'static str {
        match self {
            MessageType::NodeStatus => "NodeStatus",
            MessageType::GlobalTimeSync => "GlobalTimeSync",
            MessageType::GetNodeInfo => "GetNodeInfo",
            MessageType::BeginFirmwareUpdate => "BeginFirmwareUpdate",
            MessageType::GetTransportStats => "GetTransportStats",
            MessageType::GetDataTypeInfo => "GetDataTypeInfo",
            MessageType::ExecuteOpcode => "ExecuteOpcode",
            MessageType::Panic => "Panic",
            MessageType::RestartNode => "RestartNode",
            MessageType::RawCommand => "RawCommand",
            MessageType::ArrayCommand => "ArrayCommand",
            MessageType::GnssFixType => "GnssFixType",
            MessageType::GnssStatus => "GnssStatus",
            MessageType::GnssAuxiliary => "GnssAuxiliary",
            MessageType::Fix2 => "Fix2",
            MessageType::Magnetometer => "Magnetometer",
            MessageType::Accelerometer => "Accelerometer",
            MessageType::Gyroscope => "Gyroscope",
            MessageType::Barometer => "Barometer",
            MessageType::Temperature => "Temperature",
            MessageType::Humidity => "Humidity",
            MessageType::Flow => "Flow",
            MessageType::RangeSensor => "RangeSensor",
            MessageType::ImuData => "ImuData",
            MessageType::ActuatorStatus => "ActuatorStatus",
            MessageType::ActuatorArrayCommand => "ActuatorArrayCommand",
            MessageType::ESCStatus => "ESCStatus",
            MessageType::Unknown(_) => "Unknown",
        }
    }
}

/// Parsed DroneCAN message
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Message {
    pub message_type: MessageType,
    pub priority: u8,
    pub source_node_id: u8,
    pub destination_node_id: Option<u8>,
    pub transfer_id: u8,
    pub payload: Bytes,
    pub timestamp: DateTime<Utc>,
}

impl Message {
    pub fn new(
        message_type: MessageType,
        priority: u8,
        source_node_id: u8,
        payload: impl Into<Bytes>,
    ) -> Self {
        Self {
            message_type,
            priority,
            source_node_id,
            destination_node_id: None,
            transfer_id: 0,
            payload: payload.into(),
            timestamp: Utc::now(),
        }
    }
}
EOF

cat > crates/dronecan-core/src/transfer.rs << 'EOF'
//! Transfer reassembly and management

use crate::{CanFrame, Error, Message, MessageType, Result};
use bytes::{Bytes, BytesMut};
use std::collections::HashMap;
use std::time::{Duration, Instant};

/// Transfer key for tracking multi-frame transfers
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct TransferKey {
    source_node_id: u8,
    data_type_id: u16,
    transfer_id: u8,
}

/// Multi-frame transfer state
#[derive(Debug)]
struct TransferState {
    frames: Vec<CanFrame>,
    last_toggle: bool,
    started: Instant,
}

/// Transfer assembler for multi-frame message reconstruction
pub struct TransferAssembler {
    transfers: HashMap<TransferKey, TransferState>,
    timeout: Duration,
}

impl TransferAssembler {
    pub fn new(timeout: Duration) -> Self {
        Self {
            transfers: HashMap::new(),
            timeout,
        }
    }

    pub fn process_frame(&mut self, frame: CanFrame) -> Result<Option<Transfer>> {
        let key = TransferKey {
            source_node_id: frame.id.source_node_id(),
            data_type_id: frame.id.data_type_id(),
            transfer_id: frame.transfer_id(),
        };

        // Clean up timed out transfers
        self.cleanup_timeouts();

        // Single frame transfer
        if frame.is_start_of_transfer() && frame.is_end_of_transfer() {
            return Ok(Some(Transfer::from_single_frame(frame)?));
        }

        // Multi-frame transfer
        if frame.is_start_of_transfer() {
            // Start new transfer
            self.transfers.insert(
                key,
                TransferState {
                    frames: vec![frame.clone()],
                    last_toggle: frame.toggle_bit(),
                    started: Instant::now(),
                },
            );
            return Ok(None);
        }

        // Continue existing transfer
        if let Some(state) = self.transfers.get_mut(&key) {
            // Verify toggle bit alternation
            if state.last_toggle == frame.toggle_bit() {
                // Duplicate or out-of-order frame, ignore
                return Ok(None);
            }

            state.last_toggle = frame.toggle_bit();
            state.frames.push(frame.clone());

            if frame.is_end_of_transfer() {
                // Transfer complete
                let frames = self.transfers.remove(&key).unwrap().frames;
                return Transfer::from_frames(frames).map(Some);
            }
        }

        Ok(None)
    }

    fn cleanup_timeouts(&mut self) {
        let timeout = self.timeout;
        self.transfers.retain(|_, state| {
            state.started.elapsed() < timeout
        });
    }

    pub fn pending_count(&self) -> usize {
        self.transfers.len()
    }
}

/// Complete transfer with reassembled payload
#[derive(Debug, Clone)]
pub struct Transfer {
    pub message_type: MessageType,
    pub priority: u8,
    pub source_node_id: u8,
    pub destination_node_id: Option<u8>,
    pub transfer_id: u8,
    pub payload: Bytes,
    pub timestamp_us: u64,
}

impl Transfer {
    fn from_single_frame(frame: CanFrame) -> Result<Self> {
        let payload = Bytes::copy_from_slice(frame.payload());
        
        Ok(Self {
            message_type: MessageType::from_data_type_id(frame.id.data_type_id()),
            priority: frame.id.priority(),
            source_node_id: frame.id.source_node_id(),
            destination_node_id: frame.id.destination_node_id(),
            transfer_id: frame.transfer_id(),
            payload,
            timestamp_us: frame.timestamp_us,
        })
    }

    fn from_frames(frames: Vec<CanFrame>) -> Result<Self> {
        if frames.is_empty() {
            return Err(Error::InvalidTransfer("No frames".to_string()));
        }

        let first = &frames[0];
        let last = frames.last().unwrap();

        // Combine payloads
        let mut payload = BytesMut::new();
        for frame in &frames {
            payload.extend_from_slice(frame.payload());
        }

        // Verify and remove CRC from last frame
        if payload.len() >= 2 {
            let data_len = payload.len() - 2;
            let crc_bytes = &payload[data_len..];
            let crc = u16::from_le_bytes([crc_bytes[0], crc_bytes[1]]);
            
            let calculated_crc = crc16(&payload[..data_len]);
            if crc != calculated_crc {
                return Err(Error::CrcMismatch {
                    expected: crc,
                    actual: calculated_crc,
                });
            }
            
            payload.truncate(data_len);
        }

        Ok(Self {
            message_type: MessageType::from_data_type_id(first.id.data_type_id()),
            priority: first.id.priority(),
            source_node_id: first.id.source_node_id(),
            destination_node_id: first.id.destination_node_id(),
            transfer_id: first.transfer_id(),
            payload: payload.freeze(),
            timestamp_us: last.timestamp_us,
        })
    }

    pub fn to_message(&self) -> Message {
        Message {
            message_type: self.message_type,
            priority: self.priority,
            source_node_id: self.source_node_id,
            destination_node_id: self.destination_node_id,
            transfer_id: self.transfer_id,
            payload: self.payload.clone(),
            timestamp: chrono::Utc::now(),
        }
    }
}

/// CRC-16-CCITT calculation
fn crc16(data: &[u8]) -> u16 {
    let mut crc: u16 = 0xFFFF;
    
    for &byte in data {
        crc ^= (byte as u16) << 8;
        for _ in 0..8 {
            if (crc & 0x8000) != 0 {
                crc = (crc << 1) ^ 0x1021;
            } else {
                crc <<= 1;
            }
        }
    }
    
    crc
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_crc16() {
        let data = b"123456789";
        let crc = crc16(data);
        assert_eq!(crc, 0x29B1); // Known CRC-16-CCITT value
    }
}
EOF

cat > crates/dronecan-core/src/types.rs << 'EOF'
//! Common DroneCAN data types

use serde::{Deserialize, Serialize};

/// Node health status
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[repr(u8)]
pub enum NodeHealth {
    Ok = 0,
    Warning = 1,
    Error = 2,
    Critical = 3,
}

/// Node mode
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[repr(u8)]
pub enum NodeMode {
    Operational = 0,
    Initialization = 1,
    Maintenance = 2,
    SoftwareUpdate = 3,
    Offline = 7,
}

/// Node status message payload
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NodeStatus {
    pub uptime_sec: u32,
    pub health: NodeHealth,
    pub mode: NodeMode,
    pub sub_mode: u8,
    pub vendor_specific_status_code: u16,
}

/// 3D vector (used for IMU, GPS, etc.)
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct Vector3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

/// Quaternion for orientation
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct Quaternion {
    pub w: f32,
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

/// GPS fix type
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[repr(u8)]
pub enum GnssFixType {
    NoFix = 0,
    Time = 1,
    Fix2D = 2,
    Fix3D = 3,
}

/// Actuator command
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActuatorCommand {
    pub actuator_id: u8,
    pub command_type: u8,
    pub command_value: f32,
}
EOF

echo -e "${GREEN}dronecan-core created successfully${NC}"

# ============================================================================
# CRATE 2: dronecan-parser
# ============================================================================
echo -e "${GREEN}Creating dronecan-parser...${NC}"

cat > crates/dronecan-parser/Cargo.toml << 'EOF'
[package]
name = "dronecan-parser"
version.workspace = true
edition.workspace = true
authors.workspace = true
license.workspace = true
repository.workspace = true
description = "DroneCAN message parser with zero-copy optimizations"

[dependencies]
dronecan-core = { path = "../dronecan-core" }
bytes = { workspace = true }
thiserror = { workspace = true }
serde = { workspace = true }
serde_json = { workspace = true }
tracing = { workspace = true }

[dev-dependencies]
criterion = { workspace = true }

[[bench]]
name = "parser_performance"
harness = false
EOF

cat > crates/dronecan-parser/src/lib.rs << 'EOF'
//! High-performance DroneCAN message parser with zero-copy optimizations

pub mod parser;
pub mod decoder;
pub mod validator;

pub use parser::{MessageParser, ParsedMessage};
pub use decoder::MessageDecoder;
pub use validator::MessageValidator;

use dronecan_core::{Error, Result};
use thiserror::Error;

#[derive(Error, Debug)]
pub enum ParseError {
    #[error("Core error: {0}")]
    Core(#[from] dronecan_core::Error),

    #[error("Invalid message format: {0}")]
    InvalidFormat(String),

    #[error("Unsupported message type: {0}")]
    UnsupportedType(String),

    #[error("Validation failed: {0}")]
    ValidationFailed(String),
}

pub type ParseResult<T> = std::result::Result<T, ParseError>;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parser_creation() {
        let parser = MessageParser::new();
        assert!(parser.pending_transfers() == 0);
    }
}
EOF

cat > crates/dronecan-parser/src/parser.rs << 'EOF'
//! Main message parser implementation

use crate::{ParseError, ParseResult};
use dronecan_core::{CanFrame, Transfer, TransferAssembler, Message, MessageType};
use std::time::Duration;
use tracing::{debug, trace};

/// Parsed message with metadata
#[derive(Debug, Clone)]
pub struct ParsedMessage {
    pub message: Message,
    pub latency_us: u64,
    pub frame_count: usize,
}

/// High-performance message parser
pub struct MessageParser {
    assembler: TransferAssembler,
    stats: ParserStats,
}

#[derive(Debug, Default)]
struct ParserStats {
    frames_processed: u64,
    messages_parsed: u64,
    errors: u64,
    timeouts: u64,
}

impl MessageParser {
    pub fn new() -> Self {
        Self::with_timeout(Duration::from_secs(1))
    }

    pub fn with_timeout(timeout: Duration) -> Self {
        Self {
            assembler: TransferAssembler::new(timeout),
            stats: ParserStats::default(),
        }
    }

    /// Parse a CAN frame, returning a complete message if available
    pub fn parse_frame(&mut self, frame: CanFrame) -> ParseResult<Option<ParsedMessage>> {
        self.stats.frames_processed += 1;
        trace!("Parsing frame: {:?}", frame);

        match self.assembler.process_frame(frame) {
            Ok(Some(transfer)) => {
                let message = transfer.to_message();
                self.stats.messages_parsed += 1;

                debug!(
                    "Parsed message: {:?} from node {}",
                    message.message_type.name(),
                    message.source_node_id
                );

                Ok(Some(ParsedMessage {
                    message,
                    latency_us: 0, // Could calculate from timestamp
                    frame_count: 1,
                }))
            }
            Ok(None) => Ok(None),
            Err(e) => {
                self.stats.errors += 1;
                Err(ParseError::Core(e))
            }
        }
    }

    /// Get number of pending multi-frame transfers
    pub fn pending_transfers(&self) -> usize {
        self.assembler.pending_count()
    }

    /// Get parser statistics
    pub fn stats(&self) -> (u64, u64, u64) {
        (
            self.stats.frames_processed,
            self.stats.messages_parsed,
            self.stats.errors,
        )
    }

    /// Reset parser state
    pub fn reset(&mut self) {
        self.assembler = TransferAssembler::new(Duration::from_secs(1));
        self.stats = ParserStats::default();
    }
}

impl Default for MessageParser {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dronecan_core::{FrameId, Priority};
    use bytes::Bytes;

    #[test]
    fn test_single_frame_parsing() {
        let mut parser = MessageParser::new();
        
        let frame_id = FrameId::message(Priority::Medium as u8, 341, 42).unwrap();
        let data = vec![1, 2, 3, 4, 5, 6, 7, 0xE0]; // SOT + EOT
        let frame = CanFrame::new(frame_id, data, 1000).unwrap();

        let result = parser.parse_frame(frame).unwrap();
        assert!(result.is_some());

        let parsed = result.unwrap();
        assert_eq!(parsed.message.source_node_id, 42);
        assert_eq!(parsed.message.message_type, MessageType::NodeStatus);
    }
}
EOF

cat > crates/dronecan-parser/src/decoder.rs << 'EOF'
//! Message payload decoders for specific message types

use dronecan_core::{Message, MessageType, types::*};
use bytes::Bytes;

pub struct MessageDecoder;

impl MessageDecoder {
    /// Decode a node status message
    pub fn decode_node_status(payload: &[u8]) -> Option<NodeStatus> {
        if payload.len() < 7 {
            return None;
        }

        let uptime_sec = u32::from_le_bytes([
            payload[0], payload[1], payload[2], payload[3]
        ]);
        
        let health = match payload[4] & 0x03 {
            0 => NodeHealth::Ok,
            1 => NodeHealth::Warning,
            2 => NodeHealth::Error,
            3 => NodeHealth::Critical,
            _ => return None,
        };

        let mode = match (payload[4] >> 2) & 0x07 {
            0 => NodeMode::Operational,
            1 => NodeMode::Initialization,
            2 => NodeMode::Maintenance,
            3 => NodeMode::SoftwareUpdate,
            7 => NodeMode::Offline,
            _ => return None,
        };

        let sub_mode = payload[5];
        let vendor_specific = u16::from_le_bytes([payload[6], payload[7]]);

        Some(NodeStatus {
            uptime_sec,
            health,
            mode,
            sub_mode,
            vendor_specific_status_code: vendor_specific,
        })
    }

    /// Decode a 3D vector (used for IMU, magnetometer, etc.)
    pub fn decode_vector3(payload: &[u8], offset: usize) -> Option<Vector3> {
        if payload.len() < offset + 12 {
            return None;
        }

        let x = f32::from_le_bytes([
            payload[offset], payload[offset + 1],
            payload[offset + 2], payload[offset + 3]
        ]);
        let y = f32::from_le_bytes([
            payload[offset + 4], payload[offset + 5],
            payload[offset + 6], payload[offset + 7]
        ]);
        let z = f32::from_le_bytes([
            payload[offset + 8], payload[offset + 9],
            payload[offset + 10], payload[offset + 11]
        ]);

        Some(Vector3 { x, y, z })
    }

    /// Generic decoder that attempts to decode based on message type
    pub fn decode(message: &Message) -> Option<DecodedPayload> {
        match message.message_type {
            MessageType::NodeStatus => {
                Self::decode_node_status(&message.payload).map(DecodedPayload::NodeStatus)
            }
            MessageType::Magnetometer | MessageType::Accelerometer | MessageType::Gyroscope => {
                Self::decode_vector3(&message.payload, 0).map(DecodedPayload::Vector3)
            }
            _ => None,
        }
    }
}

#[derive(Debug, Clone)]
pub enum DecodedPayload {
    NodeStatus(NodeStatus),
    Vector3(Vector3),
    Quaternion(Quaternion),
    ActuatorCommand(ActuatorCommand),
    Raw(Bytes),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_decode_node_status() {
        let payload = vec![
            0x64, 0x00, 0x00, 0x00, // uptime = 100
            0x00, // health=OK, mode=Operational
            0x00, // sub_mode
            0x00, 0x00, // vendor_specific
        ];

        let status = MessageDecoder::decode_node_status(&payload).unwrap();
        assert_eq!(status.uptime_sec, 100);
        assert_eq!(status.health, NodeHealth::Ok);
        assert_eq!(status.mode, NodeMode::Operational);
    }
}
EOF

cat > crates/dronecan-parser/src/validator.rs << 'EOF'
//! Message validation and sanity checking

use dronecan_core::{Message, MessageType};

pub struct MessageValidator;

impl MessageValidator {
    /// Validate message structure and contents
    pub fn validate(message: &Message) -> Result<(), String> {
        // Check node ID range
        if message.source_node_id > 127 {
            return Err(format!("Invalid source node ID: {}", message.source_node_id));
        }

        if let Some(dest) = message.destination_node_id {
            if dest > 127 {
                return Err(format!("Invalid destination node ID: {}", dest));
            }
        }

        // Check transfer ID
        if message.transfer_id > 31 {
            return Err(format!("Invalid transfer ID: {}", message.transfer_id));
        }

        // Type-specific validation
        match message.message_type {
            MessageType::NodeStatus => {
                if message.payload.len() < 7 {
                    return Err("NodeStatus payload too short".to_string());
                }
            }
            MessageType::Unknown(id) => {
                // Allow unknown types but log them
                tracing::warn!("Unknown message type: {}", id);
            }
            _ => {}
        }

        Ok(())
    }

    /// Check if message payload size is reasonable
    pub fn validate_payload_size(message: &Message) -> bool {
        message.payload.len() <= 4096 // MAX_TRANSFER_PAYLOAD_LENGTH
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bytes::Bytes;
    use chrono::Utc;

    #[test]
    fn test_validate_node_id() {
        let mut message = Message {
            message_type: MessageType::NodeStatus,
            priority: 16,
            source_node_id: 42,
            destination_node_id: None,
            transfer_id: 0,
            payload: Bytes::from(vec![0; 10]),
            timestamp: Utc::now(),
        };

        assert!(MessageValidator::validate(&message).is_ok());

        message.source_node_id = 200;
        assert!(MessageValidator::validate(&message).is_err());
    }
}
EOF

echo -e "${GREEN}dronecan-parser created successfully${NC}"

echo -e "${BLUE}Project structure generated successfully!${NC}"
echo -e "${BLUE}Continuing with remaining crates...${NC}"
