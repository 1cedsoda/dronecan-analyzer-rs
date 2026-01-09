//! CSV export functionality

use crate::{ExportError, ExportResult};
use dronecan_core::Message;
use std::fs::File;
use std::io::Write;
use std::path::Path;

pub fn export_csv<P: AsRef<Path>>(messages: &[Message], path: P) -> ExportResult<()> {
    let file = File::create(path)?;
    let mut writer = csv::Writer::from_writer(file);
    
    // Write header
    writer.write_record(&[
        "timestamp",
        "message_type",
        "priority",
        "source_node_id",
        "destination_node_id",
        "transfer_id",
        "payload_length",
        "payload_hex",
    ])?;
    
    // Write data
    for message in messages {
        writer.write_record(&[
            message.timestamp.to_rfc3339(),
            message.message_type.name().to_string(),
            message.priority.to_string(),
            message.source_node_id.to_string(),
            message.destination_node_id.map(|n| n.to_string()).unwrap_or_default(),
            message.transfer_id.to_string(),
            message.payload.len().to_string(),
            hex_encode(&message.payload),
        ])?;
    }
    
    writer.flush()?;
    Ok(())
}

pub fn serialize_csv(messages: &[Message]) -> ExportResult<Vec<u8>> {
    let mut writer = csv::Writer::from_writer(Vec::new());
    
    // Write header
    writer.write_record(&[
        "timestamp",
        "message_type",
        "priority",
        "source_node_id",
        "destination_node_id",
        "transfer_id",
        "payload_length",
        "payload_hex",
    ])?;
    
    // Write data
    for message in messages {
        writer.write_record(&[
            message.timestamp.to_rfc3339(),
            message.message_type.name().to_string(),
            message.priority.to_string(),
            message.source_node_id.to_string(),
            message.destination_node_id.map(|n| n.to_string()).unwrap_or_default(),
            message.transfer_id.to_string(),
            message.payload.len().to_string(),
            hex_encode(&message.payload),
        ])?;
    }
    
    writer.flush()?;
    Ok(writer.into_inner().map_err(|e| ExportError::Io(e.into_error()))?)
}

fn hex_encode(data: &[u8]) -> String {
    data.iter().map(|b| format!("{:02x}", b)).collect::<String>()
}
