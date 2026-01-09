//! Export functionality for DroneCAN messages
//!
//! Supports multiple export formats: JSON, CSV, and binary.

use dronecan_core::message::Message;
use std::path::Path;
use thiserror::Error;
use tokio::fs::File;
use tokio::io::{AsyncWriteExt, BufWriter};

#[derive(Error, Debug)]
pub enum ExportError {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    
    #[error("Serialization error: {0}")]
    Serialization(String),
    
    #[error("Unsupported format")]
    UnsupportedFormat,
}

pub type Result<T> = std::result::Result<T, ExportError>;

/// Export format
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExportFormat {
    Json,
    JsonLines,
    Csv,
    Binary,
}

impl ExportFormat {
    pub fn from_extension(ext: &str) -> Option<Self> {
        match ext.to_lowercase().as_str() {
            "json" => Some(ExportFormat::Json),
            "jsonl" | "ndjson" => Some(ExportFormat::JsonLines),
            "csv" => Some(ExportFormat::Csv),
            "bin" | "binary" => Some(ExportFormat::Binary),
            _ => None,
        }
    }
}

/// Message exporter
pub struct Exporter {
    format: ExportFormat,
}

impl Exporter {
    pub fn new(format: ExportFormat) -> Self {
        Self { format }
    }
    
    /// Export messages to file
    pub async fn export<P: AsRef<Path>>(
        &self,
        messages: &[Message],
        path: P,
    ) -> Result<()> {
        match self.format {
            ExportFormat::Json => self.export_json(messages, path).await,
            ExportFormat::JsonLines => self.export_jsonlines(messages, path).await,
            ExportFormat::Csv => self.export_csv(messages, path).await,
            ExportFormat::Binary => self.export_binary(messages, path).await,
        }
    }
    
    async fn export_json<P: AsRef<Path>>(
        &self,
        messages: &[Message],
        path: P,
    ) -> Result<()> {
        let json = serde_json::to_string_pretty(messages)
            .map_err(|e| ExportError::Serialization(e.to_string()))?;
        
        let mut file = File::create(path).await?;
        file.write_all(json.as_bytes()).await?;
        file.flush().await?;
        
        Ok(())
    }
    
    async fn export_jsonlines<P: AsRef<Path>>(
        &self,
        messages: &[Message],
        path: P,
    ) -> Result<()> {
        let file = File::create(path).await?;
        let mut writer = BufWriter::new(file);
        
        for message in messages {
            let json = serde_json::to_string(message)
                .map_err(|e| ExportError::Serialization(e.to_string()))?;
            writer.write_all(json.as_bytes()).await?;
            writer.write_all(b"\n").await?;
        }
        
        writer.flush().await?;
        Ok(())
    }
    
    async fn export_csv<P: AsRef<Path>>(
        &self,
        messages: &[Message],
        path: P,
    ) -> Result<()> {
        let file = std::fs::File::create(path)?;
        let mut writer = csv::Writer::from_writer(file);
        
        // Write header
        writer.write_record(&[
            "timestamp",
            "priority",
            "source_node_id",
            "message_type",
            "transfer_id",
        ])?;
        
        // Write data
        for message in messages {
            writer.write_record(&[
                message.timestamp.to_rfc3339(),
                format!("{:?}", message.priority),
                message.source_node_id.to_string(),
                message.message_type.name().to_string(),
                message.transfer_id.to_string(),
            ])?;
        }
        
        writer.flush()?;
        Ok(())
    }
    
    async fn export_binary<P: AsRef<Path>>(
        &self,
        messages: &[Message],
        path: P,
    ) -> Result<()> {
        let encoded = bincode::serialize(messages)
            .map_err(|e| ExportError::Serialization(e.to_string()))?;
        
        let mut file = File::create(path).await?;
        file.write_all(&encoded).await?;
        file.flush().await?;
        
        Ok(())
    }
}

/// Import messages from file
pub async fn import_messages<P: AsRef<Path>>(path: P) -> Result<Vec<Message>> {
    let ext = path
        .as_ref()
        .extension()
        .and_then(|s| s.to_str())
        .unwrap_or("");
    
    let format = ExportFormat::from_extension(ext)
        .ok_or(ExportError::UnsupportedFormat)?;
    
    match format {
        ExportFormat::Json | ExportFormat::JsonLines => {
            let content = tokio::fs::read_to_string(path).await?;
            serde_json::from_str(&content)
                .map_err(|e| ExportError::Serialization(e.to_string()))
        }
        ExportFormat::Binary => {
            let content = tokio::fs::read(path).await?;
            bincode::deserialize(&content)
                .map_err(|e| ExportError::Serialization(e.to_string()))
        }
        ExportFormat::Csv => Err(ExportError::UnsupportedFormat),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_format_from_extension() {
        assert_eq!(
            ExportFormat::from_extension("json"),
            Some(ExportFormat::Json)
        );
        assert_eq!(
            ExportFormat::from_extension("csv"),
            Some(ExportFormat::Csv)
        );
    }
}
