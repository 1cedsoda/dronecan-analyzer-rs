//! CAN frame recorder for log file creation

use crate::protocol::CanFrame;
use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::Path;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum RecorderError {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    
    #[error("Serialization error: {0}")]
    Serialization(String),
}

type Result<T> = std::result::Result<T, RecorderError>;

/// CAN frame recorder
pub struct CanRecorder {
    writer: BufWriter<File>,
    frame_count: usize,
}

impl CanRecorder {
    /// Create a new recorder
    pub fn new<P: AsRef<Path>>(path: P) -> Result<Self> {
        let file = File::create(path)?;
        let writer = BufWriter::new(file);
        
        Ok(Self {
            writer,
            frame_count: 0,
        })
    }

    /// Record a frame
    pub fn record(&mut self, frame: &CanFrame) -> Result<()> {
        // Write in JSON Lines format for easy parsing
        let json = serde_json::to_string(frame)
            .map_err(|e| RecorderError::Serialization(e.to_string()))?;
        
        writeln!(self.writer, "{}", json)?;
        self.frame_count += 1;
        
        Ok(())
    }

    /// Flush the writer
    pub fn flush(&mut self) -> Result<()> {
        self.writer.flush()?;
        Ok(())
    }

    /// Get number of recorded frames
    pub fn frame_count(&self) -> usize {
        self.frame_count
    }
}

impl Drop for CanRecorder {
    fn drop(&mut self) {
        let _ = self.flush();
    }
}
