//! Multi-frame transfer handling

use crate::{CanFrame, Error, Result};
use bytes::{BufMut, Bytes, BytesMut};
use std::collections::HashMap;

/// Transfer state for multi-frame message reconstruction
#[derive(Debug)]
pub struct Transfer {
    pub transfer_id: u8,
    pub payload: BytesMut,
    pub frame_count: usize,
    pub is_complete: bool,
    pub timestamp: chrono::DateTime<chrono::Utc>,
}

impl Transfer {
    pub fn new(transfer_id: u8) -> Self {
        Self {
            transfer_id,
            payload: BytesMut::new(),
            frame_count: 0,
            is_complete: false,
            timestamp: chrono::Utc::now(),
        }
    }
    
    /// Add a frame to this transfer
    pub fn add_frame(&mut self, frame: &CanFrame) -> Result<()> {
        if self.is_complete {
            return Err(Error::InvalidTransfer("Transfer already complete".into()));
        }
        
        let payload = frame.payload();
        self.payload.put_slice(payload);
        self.frame_count += 1;
        
        if frame.is_end_of_transfer() {
            self.is_complete = true;
        }
        
        Ok(())
    }
    
    /// Get the completed payload
    pub fn payload(&self) -> Result<Bytes> {
        if !self.is_complete {
            return Err(Error::IncompleteTransfer);
        }
        Ok(self.payload.clone().freeze())
    }
    
    /// Verify transfer CRC
    pub fn verify_crc(&self) -> Result<()> {
        if self.payload.len() < 2 {
            return Err(Error::InvalidTransfer("Payload too short for CRC".into()));
        }
        
        let payload_len = self.payload.len();
        let crc_bytes = &self.payload[payload_len - 2..];
        let expected_crc = u16::from_le_bytes([crc_bytes[0], crc_bytes[1]]);
        
        let data = &self.payload[..payload_len - 2];
        let actual_crc = crc16(data);
        
        if expected_crc != actual_crc {
            return Err(Error::CrcMismatch {
                expected: expected_crc,
                actual: actual_crc,
            });
        }
        
        Ok(())
    }
}

/// Transfer assembler for reconstructing multi-frame transfers
#[derive(Debug)]
pub struct TransferAssembler {
    transfers: HashMap<TransferKey, Transfer>,
    timeout_ms: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct TransferKey {
    source_node_id: u8,
    transfer_id: u8,
}

impl TransferAssembler {
    pub fn new() -> Self {
        Self {
            transfers: HashMap::new(),
            timeout_ms: 1000, // 1 second timeout
        }
    }
    
    pub fn with_timeout(timeout_ms: u64) -> Self {
        Self {
            transfers: HashMap::new(),
            timeout_ms,
        }
    }
    
    /// Process a frame and return completed transfer if available
    pub fn process_frame(&mut self, frame: &CanFrame) -> Result<Option<Transfer>> {
        let transfer_id = frame.transfer_id()
            .ok_or_else(|| Error::InvalidFrame("Frame has no transfer ID".into()))?;
        
        let key = TransferKey {
            source_node_id: frame.id.source_node_id(),
            transfer_id,
        };
        
        // Remove expired transfers
        self.cleanup_expired();
        
        // Single-frame transfer
        if frame.is_start_of_transfer() && frame.is_end_of_transfer() {
            let mut transfer = Transfer::new(transfer_id);
            transfer.add_frame(frame)?;
            return Ok(Some(transfer));
        }
        
        // Multi-frame transfer
        let transfer = self.transfers.entry(key).or_insert_with(|| Transfer::new(transfer_id));
        transfer.add_frame(frame)?;
        
        if transfer.is_complete {
            Ok(Some(self.transfers.remove(&key).unwrap()))
        } else {
            Ok(None)
        }
    }
    
    /// Remove expired incomplete transfers
    fn cleanup_expired(&mut self) {
        let now = chrono::Utc::now();
        let timeout = chrono::Duration::milliseconds(self.timeout_ms as i64);
        
        self.transfers.retain(|_, transfer| {
            now.signed_duration_since(transfer.timestamp) < timeout
        });
    }
    
    /// Get number of pending transfers
    pub fn pending_count(&self) -> usize {
        self.transfers.len()
    }
}

impl Default for TransferAssembler {
    fn default() -> Self {
        Self::new()
    }
}

/// CRC-16-CCITT-FALSE implementation for DroneCAN
pub fn crc16(data: &[u8]) -> u16 {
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
    use crate::FrameId;

    #[test]
    fn test_crc16() {
        let data = b"123456789";
        let crc = crc16(data);
        assert_eq!(crc, 0x29B1); // Known CRC-16-CCITT-FALSE value
    }

    #[test]
    fn test_single_frame_transfer() {
        let mut assembler = TransferAssembler::new();
        
        let id = FrameId::new(0x107D552A).unwrap();
        let data = vec![0x01, 0x02, 0x03, 0xC0]; // Start + End flags
        let frame = CanFrame::new(id, Bytes::from(data));
        
        let result = assembler.process_frame(&frame);
        assert!(result.is_ok());
    }
}
