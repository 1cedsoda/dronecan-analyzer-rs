//! Binary export using bincode

use super::{Exporter, ExportError, Result};
use crate::analyzer::MessageStatistics;
use crate::protocol::Message;
use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::Path;

pub struct BinaryExporter {
    writer: BufWriter<File>,
}

impl BinaryExporter {
    pub fn new<P: AsRef<Path>>(path: P) -> Result<Self> {
        let file = File::create(path)?;
        let writer = BufWriter::new(file);
        
        Ok(Self { writer })
    }
}

impl Exporter for BinaryExporter {
    fn export_message(&mut self, message: &Message) -> Result<()> {
        let encoded = bincode::serialize(message)
            .map_err(|e| ExportError::Serialization(e.to_string()))?;
        
        // Write length prefix
        let len = encoded.len() as u32;
        self.writer.write_all(&len.to_le_bytes())?;
        
        // Write data
        self.writer.write_all(&encoded)?;
        
        Ok(())
    }

    fn export_statistics(&mut self, stats: &MessageStatistics) -> Result<()> {
        let encoded = bincode::serialize(stats)
            .map_err(|e| ExportError::Serialization(e.to_string()))?;
        
        let len = encoded.len() as u32;
        self.writer.write_all(&len.to_le_bytes())?;
        self.writer.write_all(&encoded)?;
        
        Ok(())
    }

    fn flush(&mut self) -> Result<()> {
        self.writer.flush()?;
        Ok(())
    }
}

impl Drop for BinaryExporter {
    fn drop(&mut self) {
        let _ = self.flush();
    }
}
