//! CSV export functionality

use super::{Exporter, ExportError, Result};
use crate::analyzer::MessageStatistics;
use crate::protocol::Message;
use csv::Writer;
use std::fs::File;
use std::path::Path;

pub struct CsvExporter {
    writer: Writer<File>,
}

impl CsvExporter {
    pub fn new<P: AsRef<Path>>(path: P) -> Result<Self> {
        let file = File::create(path)?;
        let mut writer = Writer::from_writer(file);
        
        // Write header
        writer.write_record(&[
            "timestamp",
            "node_id",
            "priority",
            "message_type",
            "data",
        ])?;
        
        Ok(Self { writer })
    }
}

impl Exporter for CsvExporter {
    fn export_message(&mut self, message: &Message) -> Result<()> {
        let data_json = serde_json::to_string(&message.message_type)
            .map_err(|e| ExportError::Serialization(e.to_string()))?;
        
        self.writer.write_record(&[
            message.timestamp.to_rfc3339(),
            message.source_node_id.to_string(),
            format!("{:?}", message.priority),
            message.message_type.type_name().to_string(),
            data_json,
        ])?;
        
        Ok(())
    }

    fn export_statistics(&mut self, _stats: &MessageStatistics) -> Result<()> {
        // Statistics export not implemented for CSV
        Ok(())
    }

    fn flush(&mut self) -> Result<()> {
        self.writer.flush()?;
        Ok(())
    }
}

impl Drop for CsvExporter {
    fn drop(&mut self) {
        let _ = self.flush();
    }
}
