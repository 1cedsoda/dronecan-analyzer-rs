//! JSON export functionality

use crate::{ExportError, ExportResult};
use dronecan_core::Message;
use serde::Serialize;
use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::Path;

/// Message wrapper for JSON export
#[derive(Serialize)]
struct MessageExport<'a> {
    message_type: &'a str,
    priority: u8,
    source_node_id: u8,
    destination_node_id: Option<u8>,
    transfer_id: u8,
    payload_hex: String,
    timestamp: String,
}

impl<'a> From<&'a Message> for MessageExport<'a> {
    fn from(msg: &'a Message) -> Self {
        Self {
            message_type: msg.message_type.name(),
            priority: msg.priority,
            source_node_id: msg.source_node_id,
            destination_node_id: msg.destination_node_id,
            transfer_id: msg.transfer_id,
            payload_hex: hex::encode(&msg.payload),
            timestamp: msg.timestamp.to_rfc3339(),
        }
    }
}

pub fn export_json<P: AsRef<Path>>(messages: &[Message], path: P) -> ExportResult<()> {
    let file = File::create(path)?;
    let writer = BufWriter::new(file);
    
    let exports: Vec<MessageExport> = messages.iter().map(Into::into).collect();
    
    serde_json::to_writer_pretty(writer, &exports)
        .map_err(|e| ExportError::Serialization(e.to_string()))?;
    
    Ok(())
}

pub fn export_jsonlines<P: AsRef<Path>>(messages: &[Message], path: P) -> ExportResult<()> {
    let file = File::create(path)?;
    let mut writer = BufWriter::new(file);
    
    for message in messages {
        let export: MessageExport = message.into();
        let json = serde_json::to_string(&export)
            .map_err(|e| ExportError::Serialization(e.to_string()))?;
        writeln!(writer, "{}", json)?;
    }
    
    Ok(())
}

pub fn serialize_json(messages: &[Message]) -> ExportResult<Vec<u8>> {
    let exports: Vec<MessageExport> = messages.iter().map(Into::into).collect();
    
    serde_json::to_vec_pretty(&exports)
        .map_err(|e| ExportError::Serialization(e.to_string()))
}

pub fn serialize_jsonlines(messages: &[Message]) -> ExportResult<Vec<u8>> {
    let mut output = Vec::new();
    
    for message in messages {
        let export: MessageExport = message.into();
        let json = serde_json::to_string(&export)
            .map_err(|e| ExportError::Serialization(e.to_string()))?;
        output.extend_from_slice(json.as_bytes());
        output.push(b'\n');
    }
    
    Ok(output)
}

// Simple hex encoding
mod hex {
    pub fn encode(data: &[u8]) -> String {
        data.iter()
            .map(|b| format!("{:02x}", b))
            .collect::<String>()
    }
}
