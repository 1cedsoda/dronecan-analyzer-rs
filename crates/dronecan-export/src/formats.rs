//! Export format definitions

use crate::{ExportError, ExportResult};
use dronecan_core::Message;
use std::path::Path;

/// Supported export formats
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
            "bin" | "dat" => Some(ExportFormat::Binary),
            _ => None,
        }
    }

    pub fn extension(&self) -> &'static str {
        match self {
            ExportFormat::Json => "json",
            ExportFormat::JsonLines => "jsonl",
            ExportFormat::Csv => "csv",
            ExportFormat::Binary => "bin",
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
    pub fn export_to_file<P: AsRef<Path>>(
        &self,
        messages: &[Message],
        path: P,
    ) -> ExportResult<()> {
        match self.format {
            ExportFormat::Json => crate::json::export_json(messages, path),
            ExportFormat::JsonLines => crate::json::export_jsonlines(messages, path),
            ExportFormat::Csv => crate::csv::export_csv(messages, path),
            ExportFormat::Binary => crate::binary::export_binary(messages, path),
        }
    }

    /// Export messages to bytes
    pub fn export_to_bytes(&self, messages: &[Message]) -> ExportResult<Vec<u8>> {
        match self.format {
            ExportFormat::Json => crate::json::serialize_json(messages),
            ExportFormat::JsonLines => crate::json::serialize_jsonlines(messages),
            ExportFormat::Csv => crate::csv::serialize_csv(messages),
            ExportFormat::Binary => crate::binary::serialize_binary(messages),
        }
    }
}
