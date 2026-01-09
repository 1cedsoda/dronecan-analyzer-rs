//! Message processing pipeline

use crate::parser::{MessageFilter, MessageParser};
use crate::protocol::{CanFrame, Message, ParsedFrame};
use std::time::Duration;
use tokio::sync::mpsc;
use tracing::{debug, error};

/// Message processor that handles parsing and filtering
pub struct MessageProcessor {
    parser: MessageParser,
    filter: Option<MessageFilter>,
    output: mpsc::Sender<Message>,
}

impl MessageProcessor {
    pub fn new(
        timeout: Duration,
        filter: Option<MessageFilter>,
        buffer_size: usize,
    ) -> (Self, mpsc::Receiver<Message>) {
        let (tx, rx) = mpsc::channel(buffer_size);
        
        let processor = Self {
            parser: MessageParser::new(timeout),
            filter,
            output: tx,
        };
        
        (processor, rx)
    }

    /// Process a CAN frame
    pub async fn process_can_frame(&mut self, frame: CanFrame) -> Result<(), String> {
        let parsed = frame
            .parse()
            .map_err(|e| format!("Frame parse error: {}", e))?;
        
        self.process_parsed_frame(parsed).await
    }

    /// Process a parsed frame
    pub async fn process_parsed_frame(&mut self, frame: ParsedFrame) -> Result<(), String> {
        if let Some(message) = self.parser.process_frame(frame) {
            if let Some(ref filter) = self.filter {
                if !filter.matches(&message) {
                    debug!("Message filtered out");
                    return Ok(());
                }
            }
            
            if let Err(e) = self.output.send(message).await {
                error!("Failed to send message: {}", e);
                return Err(format!("Send error: {}", e));
            }
        }
        
        Ok(())
    }

    /// Update filter
    pub fn set_filter(&mut self, filter: Option<MessageFilter>) {
        self.filter = filter;
    }

    /// Get statistics
    pub fn stats(&self) -> ProcessorStats {
        ProcessorStats {
            in_progress_transfers: self.parser.in_progress_count(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct ProcessorStats {
    pub in_progress_transfers: usize,
}
