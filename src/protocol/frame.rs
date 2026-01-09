//! CAN frame parsing and manipulation

use super::{ProtocolError, Result};
use bytes::Bytes;
use serde::{Deserialize, Serialize};
use std::fmt;

/// CAN frame ID with parsed DroneCAN fields
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct FrameId {
    /// Raw CAN ID
    pub raw: u32,
    /// Message priority (0-7, lower is higher priority)
    pub priority: u8,
    /// Message type ID
    pub message_type: u16,
    /// Source node ID
    pub source_node_id: u8,
    /// Transfer ID
    pub transfer_id: u8,
    /// Last frame flag
    pub last_frame: bool,
    /// Service not message flag
    pub service_not_message: bool,
}

impl FrameId {
    /// Parse a CAN ID into DroneCAN frame ID
    pub fn parse(can_id: u32) -> Result<Self> {
        // DroneCAN uses 29-bit extended CAN ID
        if can_id > 0x1FFFFFFF {
            return Err(ProtocolError::InvalidFrameId(can_id));
        }

        let priority = ((can_id >> 24) & 0x1F) as u8;
        let message_type = ((can_id >> 8) & 0xFFFF) as u16;
        let source_node_id = (can_id & 0x7F) as u8;
        let service_not_message = ((can_id >> 7) & 1) == 1;
        
        // Transfer ID and last frame are in the tail byte of the frame data
        // We'll extract them during frame parsing
        Ok(Self {
            raw: can_id,
            priority,
            message_type,
            source_node_id,
            transfer_id: 0, // Will be set from frame data
            last_frame: false, // Will be set from frame data
            service_not_message,
        })
    }

    /// Construct a CAN ID from DroneCAN fields
    pub fn build(
        priority: u8,
        message_type: u16,
        source_node_id: u8,
        service_not_message: bool,
    ) -> u32 {
        let mut can_id = 0u32;
        can_id |= (priority as u32 & 0x1F) << 24;
        can_id |= (message_type as u32 & 0xFFFF) << 8;
        can_id |= (service_not_message as u32) << 7;
        can_id |= source_node_id as u32 & 0x7F;
        can_id
    }
}

impl fmt::Display for FrameId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "FrameId {{ pri: {}, type: {}, src: {}, tid: {} }}",
            self.priority, self.message_type, self.source_node_id, self.transfer_id
        )
    }
}

/// Parsed CAN frame with DroneCAN metadata
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ParsedFrame {
    /// Frame ID information
    pub frame_id: FrameId,
    /// Frame data payload
    pub data: Bytes,
    /// Timestamp of frame reception
    pub timestamp: chrono::DateTime<chrono::Utc>,
}

impl ParsedFrame {
    /// Parse a raw CAN frame
    pub fn parse(can_id: u32, data: &[u8]) -> Result<Self> {
        if data.is_empty() || data.len() > 8 {
            return Err(ProtocolError::InvalidDataLength {
                expected: 8,
                actual: data.len(),
            });
        }

        let mut frame_id = FrameId::parse(can_id)?;
        
        // Extract tail byte (last byte contains transfer metadata)
        let tail_byte = data[data.len() - 1];
        frame_id.transfer_id = tail_byte & 0x1F;
        frame_id.last_frame = (tail_byte >> 7) == 1;

        Ok(Self {
            frame_id,
            data: Bytes::copy_from_slice(data),
            timestamp: chrono::Utc::now(),
        })
    }

    /// Get the payload data (without tail byte)
    pub fn payload(&self) -> &[u8] {
        if self.data.len() > 1 {
            &self.data[..self.data.len() - 1]
        } else {
            &[]
        }
    }

    /// Check if this is a single-frame transfer
    pub fn is_single_frame(&self) -> bool {
        self.frame_id.last_frame && self.frame_id.transfer_id == 0
    }
}

/// Raw CAN frame wrapper
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CanFrame {
    pub id: u32,
    pub data: Vec<u8>,
    pub timestamp: chrono::DateTime<chrono::Utc>,
}

impl CanFrame {
    pub fn new(id: u32, data: Vec<u8>) -> Self {
        Self {
            id,
            data,
            timestamp: chrono::Utc::now(),
        }
    }

    pub fn parse(&self) -> Result<ParsedFrame> {
        ParsedFrame::parse(self.id, &self.data)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_frame_id_parse() {
        let can_id = 0x10E54500; // Example DroneCAN ID
        let frame_id = FrameId::parse(can_id).unwrap();
        assert_eq!(frame_id.raw, can_id);
    }

    #[test]
    fn test_frame_id_build() {
        let can_id = FrameId::build(4, 341, 42, false);
        let frame_id = FrameId::parse(can_id).unwrap();
        assert_eq!(frame_id.priority, 4);
        assert_eq!(frame_id.message_type, 341);
        assert_eq!(frame_id.source_node_id, 42);
    }

    #[test]
    fn test_parsed_frame() {
        let data = vec![0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x80];
        let frame = ParsedFrame::parse(0x10E54500, &data).unwrap();
        assert_eq!(frame.payload().len(), 7);
        assert!(frame.frame_id.last_frame);
    }
}
