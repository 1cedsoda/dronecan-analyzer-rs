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
