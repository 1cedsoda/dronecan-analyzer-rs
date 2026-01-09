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
