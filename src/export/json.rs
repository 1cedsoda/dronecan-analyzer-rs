//! JSON export functionality

use super::{Exporter, ExportError, Result};
use crate::analyzer::MessageStatistics;
use crate::protocol::Message;
use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::Path;

pub struct JsonExporter {
    writer: BufWriter<File>,
    messages: Vec<Message>,
    json_lines: bool,
}

impl JsonExporter {
    pub fn new<P: AsRef<Path>>(path: P, json_lines: bool) -> Result<Self> {
        let file = File::create(path)?;
        let writer = BufWriter::new(file);
        
        Ok(Self {
            writer,
            messages: Vec::new(),
            json_lines,
        })
    }
}

impl Exporter for JsonExporter {
    fn export_message(&mut self, message: &Message) -> Result<()> {
        if self.json_lines {
            // JSON Lines format: one JSON object per line
            let json = serde_json::to_string(message)
                .map_err(|e| ExportError::Serialization(e.to_string()))?;
            writeln!(self.writer, "{}", json)?;
        } else {
            // Collect messages for batch export
            self.messages.push(message.clone());
        }
        Ok(())
    }

    fn export_statistics(&mut self, stats: &MessageStatistics) -> Result<()> {
        let json = serde_json::to_string_pretty(stats)
            .map_err(|e| ExportError::Serialization(e.to_string()))?;
        writeln!(self.writer, "{}", json)?;
        Ok(())
    }

    fn flush(&mut self) -> Result<()> {
        if !self.json_lines && !self.messages.is_empty() {
            let json = serde_json::to_string_pretty(&self.messages)
                .map_err(|e| ExportError::Serialization(e.to_string()))?;
            write!(self.writer, "{}", json)?;
        }
        self.writer.flush()?;
        Ok(())
    }
}

impl Drop for JsonExporter {
    fn drop(&mut self) {
        let _ = self.flush();
    }
}
