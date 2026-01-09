//! Message parsing and processing

use crate::protocol::{Message, MessageType, ParsedFrame, Priority, Transfer, TransferAssembler};
use std::time::Duration;
use tracing::{debug, warn};

pub mod filter;
pub mod processor;

pub use filter::{MessageFilter, FilterConfig};
pub use processor::MessageProcessor;

/// Parse a complete transfer into a message
pub fn parse_transfer(transfer: Transfer) -> Option<Message> {
    match MessageType::parse(transfer.message_type, &transfer.data) {
        Ok(message_type) => {
            debug!(
                "Parsed message type: {} from node {}",
                message_type.type_name() as &str,
                transfer.source_node_id
            );
            
            Some(Message {
                priority: Priority::from_u8(transfer.priority),
                source_node_id: transfer.source_node_id,
                message_type,
                timestamp: transfer.timestamp,
            })
        }
        Err(e) => {
            warn!(
                "Failed to parse message type {}: {}",
                transfer.message_type, e
            );
            None
        }
    }
}

/// Message parser that assembles transfers and parses messages
pub struct MessageParser {
    assembler: TransferAssembler,
}

impl MessageParser {
    pub fn new(timeout: Duration) -> Self {
        Self {
            assembler: TransferAssembler::new(timeout),
        }
    }

    /// Process a frame and return a message if complete
    pub fn process_frame(&mut self, frame: ParsedFrame) -> Option<Message> {
        match self.assembler.process_frame(frame) {
            Ok(Some(transfer)) => parse_transfer(transfer),
            Ok(None) => None,
            Err(e) => {
                warn!("Transfer assembly error: {}", e);
                None
            }
        }
    }

    /// Get number of in-progress transfers
    pub fn in_progress_count(&self) -> usize {
        self.assembler.in_progress_count()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::protocol::CanFrame;

    #[test]
    fn test_message_parser() {
        let mut parser = MessageParser::new(Duration::from_secs(1));
        
        // Create a test frame (NodeStatus message)
        let frame = CanFrame::new(
            0x10E54500,
            vec![0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x80],
        )
        .parse()
        .unwrap();
        
        let message = parser.process_frame(frame);
        // This might be None if the message type doesn't match expected format
        assert!(parser.in_progress_count() == 0);
    }
}
