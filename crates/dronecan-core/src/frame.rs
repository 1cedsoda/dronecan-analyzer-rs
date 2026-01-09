//! CAN frame representation and parsing

use crate::{Error, Result};
use bytes::{Buf, BufMut, Bytes, BytesMut};
use serde::{Deserialize, Serialize};
use std::fmt;

/// CAN frame identifier (29-bit extended)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct FrameId(u32);

impl FrameId {
    /// Create a new frame ID
    pub fn new(id: u32) -> Result<Self> {
        if id > 0x1FFF_FFFF {
            return Err(Error::InvalidMessageId(id));
        }
        Ok(Self(id))
    }
    
    /// Get raw ID value
    pub fn as_u32(&self) -> u32 {
        self.0
    }
    
    /// Extract priority (bits 26-28)
    pub fn priority(&self) -> u8 {
        ((self.0 >> 26) & 0x7) as u8
    }
    
    /// Extract message type discriminator (bit 25)
    pub fn is_service(&self) -> bool {
        (self.0 & (1 << 25)) != 0
    }
    
    /// Extract message type ID (bits 8-24 for message frames)
    pub fn message_type_id(&self) -> u16 {
        ((self.0 >> 8) & 0xFFFF) as u16
    }
    
    /// Extract service type ID (bits 16-23 for service frames)
    pub fn service_type_id(&self) -> u8 {
        ((self.0 >> 16) & 0xFF) as u8
    }
    
    /// Extract source node ID (bits 0-6)
    pub fn source_node_id(&self) -> u8 {
        (self.0 & 0x7F) as u8
    }
    
    /// Extract destination node ID (bits 8-14 for service frames)
    pub fn dest_node_id(&self) -> u8 {
        ((self.0 >> 8) & 0x7F) as u8
    }
    
    /// Check if this is the last frame in a multi-frame transfer
    pub fn is_last_frame(&self, tail_byte: u8) -> bool {
        (tail_byte & 0x80) != 0
    }
}

impl fmt::Display for FrameId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:08X}", self.0)
    }
}

/// CAN frame with data payload
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CanFrame {
    /// Frame identifier
    pub id: FrameId,
    
    /// Frame data (0-8 bytes for CAN 2.0B)
    pub data: Bytes,
    
    /// Timestamp when frame was received (microseconds)
    #[serde(with = "chrono::serde::ts_microseconds")]
    pub timestamp: chrono::DateTime<chrono::Utc>,
}

impl CanFrame {
    /// Create a new CAN frame
    pub fn new(id: FrameId, data: impl Into<Bytes>) -> Self {
        Self {
            id,
            data: data.into(),
            timestamp: chrono::Utc::now(),
        }
    }
    
    /// Create a frame with explicit timestamp
    pub fn with_timestamp(
        id: FrameId,
        data: impl Into<Bytes>,
        timestamp: chrono::DateTime<chrono::Utc>,
    ) -> Self {
        Self {
            id,
            data: data.into(),
            timestamp,
        }
    }
    
    /// Get the transfer ID from the tail byte
    pub fn transfer_id(&self) -> Option<u8> {
        self.data.last().map(|&tail| tail & 0x1F)
    }
    
    /// Check if this is a start of transfer frame
    pub fn is_start_of_transfer(&self) -> bool {
        self.data.last().map_or(false, |&tail| (tail & 0x80) != 0)
    }
    
    /// Check if this is an end of transfer frame
    pub fn is_end_of_transfer(&self) -> bool {
        self.data.last().map_or(false, |&tail| (tail & 0x40) != 0)
    }
    
    /// Get toggle bit
    pub fn toggle_bit(&self) -> bool {
        self.data.last().map_or(false, |&tail| (tail & 0x20) != 0)
    }
    
    /// Parse frame from raw CAN data
    pub fn from_raw(id: u32, data: &[u8], timestamp: chrono::DateTime<chrono::Utc>) -> Result<Self> {
        if data.len() > 8 {
            return Err(Error::InvalidFrame("CAN frame data exceeds 8 bytes".into()));
        }
        
        let frame_id = FrameId::new(id)?;
        Ok(Self {
            id: frame_id,
            data: Bytes::copy_from_slice(data),
            timestamp,
        })
    }
    
    /// Get payload (data without tail byte)
    pub fn payload(&self) -> &[u8] {
        if self.data.is_empty() {
            &[]
        } else {
            &self.data[..self.data.len() - 1]
        }
    }
}

impl fmt::Display for CanFrame {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "CanFrame {{ id: {}, len: {}, data: [", self.id, self.data.len())?;
        for (i, byte) in self.data.iter().enumerate() {
            if i > 0 {
                write!(f, " ")?;
            }
            write!(f, "{:02X}", byte)?;
        }
        write!(f, "], ts: {} }}", self.timestamp)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_frame_id_parsing() {
        let id = FrameId::new(0x107D552A).unwrap();
        assert_eq!(id.priority(), 4);
        assert_eq!(id.source_node_id(), 42);
    }

    #[test]
    fn test_frame_creation() {
        let id = FrameId::new(0x107D552A).unwrap();
        let data = vec![0x01, 0x02, 0x03, 0x04];
        let frame = CanFrame::new(id, Bytes::from(data));
        
        assert_eq!(frame.data.len(), 4);
        assert_eq!(frame.id, id);
    }
}
