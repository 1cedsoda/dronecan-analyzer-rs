//! Export functionality for messages and statistics

use crate::protocol::Message;
use crate::analyzer::MessageStatistics;
use std::path::Path;
use thiserror::Error;

pub mod json;
pub mod csv;
pub mod binary;

pub use self::json::JsonExporter;
pub use self::csv::CsvExporter;
pub use self::binary::BinaryExporter;

#[derive(Error, Debug)]
pub enum ExportError {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    
    #[error("Serialization error: {0}")]
    Serialization(String),
    
    #[error("CSV error: {0}")]
    Csv(String),
}

impl From<::csv::Error> for ExportError {
    fn from(err: ::csv::Error) -> Self {
        ExportError::Csv(err.to_string())
    }
}

type Result<T> = std::result::Result<T, ExportError>;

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
            "jsonl" => Some(ExportFormat::JsonLines),
            "csv" => Some(ExportFormat::Csv),
            "bin" | "bincode" => Some(ExportFormat::Binary),
            _ => None,
        }
    }
}

/// Exporter trait
pub trait Exporter {
    fn export_message(&mut self, message: &Message) -> Result<()>;
    fn export_statistics(&mut self, stats: &MessageStatistics) -> Result<()>;
    fn flush(&mut self) -> Result<()>;
}

/// Create an exporter based on format
pub fn create_exporter<P: AsRef<Path>>(
    path: P,
    format: ExportFormat,
) -> Result<Box<dyn Exporter>> {
    match format {
        ExportFormat::Json => Ok(Box::new(JsonExporter::new(path, false)?)),
        ExportFormat::JsonLines => Ok(Box::new(JsonExporter::new(path, true)?)),
        ExportFormat::Csv => Ok(Box::new(CsvExporter::new(path)?)),
        ExportFormat::Binary => Ok(Box::new(BinaryExporter::new(path)?)),
    }
}
