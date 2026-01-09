//! Multi-frame transfer assembly

use super::{ParsedFrame, ProtocolError, Result};
use std::collections::HashMap;
use std::time::{Duration, Instant};

/// Transfer key for tracking multi-frame transfers
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct TransferKey {
    source_node_id: u8,
    message_type: u16,
    transfer_id: u8,
}

/// In-progress transfer state
#[derive(Debug)]
struct TransferState {
    frames: Vec<ParsedFrame>,
    last_update: Instant,
}

/// Assembled transfer
#[derive(Debug, Clone)]
pub struct Transfer {
    pub source_node_id: u8,
    pub message_type: u16,
    pub priority: u8,
    pub data: Vec<u8>,
    pub timestamp: chrono::DateTime<chrono::Utc>,
}

/// Transfer assembler for multi-frame transfers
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

    /// Process a frame and return a complete transfer if available
    pub fn process_frame(&mut self, frame: ParsedFrame) -> Result<Option<Transfer>> {
        // Clean up old transfers
        self.cleanup_stale_transfers();

        // Handle single-frame transfers immediately
        if frame.is_single_frame() {
            return Ok(Some(Transfer {
                source_node_id: frame.frame_id.source_node_id,
                message_type: frame.frame_id.message_type,
                priority: frame.frame_id.priority,
                data: frame.payload().to_vec(),
                timestamp: frame.timestamp,
            }));
        }

        // Multi-frame transfer
        let key = TransferKey {
            source_node_id: frame.frame_id.source_node_id,
            message_type: frame.frame_id.message_type,
            transfer_id: frame.frame_id.transfer_id,
        };

        let state = self.transfers.entry(key).or_insert_with(|| TransferState {
            frames: Vec::new(),
            last_update: Instant::now(),
        });

        state.frames.push(frame.clone());
        state.last_update = Instant::now();

        // Check if transfer is complete
        if frame.frame_id.last_frame {
            let state = self.transfers.remove(&key).unwrap();
            let transfer = self.assemble_transfer(state)?;
            Ok(Some(transfer))
        } else {
            Ok(None)
        }
    }

    /// Assemble frames into a complete transfer
    fn assemble_transfer(&self, state: TransferState) -> Result<Transfer> {
        if state.frames.is_empty() {
            return Err(ProtocolError::ParseError("Empty transfer".to_string()));
        }

        // Sort frames by transfer ID to ensure correct order
        let mut frames = state.frames;
        frames.sort_by_key(|f| f.frame_id.transfer_id);

        let first_frame = &frames[0];
        let mut data = Vec::new();

        for frame in &frames {
            data.extend_from_slice(frame.payload());
        }

        Ok(Transfer {
            source_node_id: first_frame.frame_id.source_node_id,
            message_type: first_frame.frame_id.message_type,
            priority: first_frame.frame_id.priority,
            data,
            timestamp: first_frame.timestamp,
        })
    }

    /// Remove stale transfers that have timed out
    fn cleanup_stale_transfers(&mut self) {
        let now = Instant::now();
        self.transfers.retain(|_, state| {
            now.duration_since(state.last_update) < self.timeout
        });
    }

    /// Get number of in-progress transfers
    pub fn in_progress_count(&self) -> usize {
        self.transfers.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::protocol::frame::CanFrame;

    #[test]
    fn test_single_frame_transfer() {
        let mut assembler = TransferAssembler::new(Duration::from_secs(1));
        let frame = CanFrame::new(0x10E54500, vec![0x01, 0x02, 0x03, 0x80])
            .parse()
            .unwrap();
        
        let transfer = assembler.process_frame(frame).unwrap();
        assert!(transfer.is_some());
    }
}
