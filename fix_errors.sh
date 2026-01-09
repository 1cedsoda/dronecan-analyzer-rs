#!/bin/bash

# Fix 1: Create protocol module in src
cp -r src/protocol /tmp/protocol_backup 2>/dev/null || true

# Fix 2: Fix display format string
sed -i 's/{:?:8}/{:?}/g' src/monitor/display.rs

# Fix 3: Fix PerformanceMetrics import
sed -i 's/use crate::analyzer::{MessageStatistics, PerformanceMetrics};/use crate::analyzer::{MessageStatistics, performance::PerformanceMetrics};/g' src/monitor/display.rs
sed -i 's/use crate::analyzer::{MessageAnalyzer, MessageStatistics, PerformanceMetrics};/use crate::analyzer::{MessageAnalyzer, performance::PerformanceMetrics};/g' src/monitor/realtime.rs

# Fix 4: Fix socketcan Frame trait usage
cat > src/can_interface/mod.rs << 'EOF'
//! CAN bus interface for real-time message reception

use crate::protocol::{CanFrame, ParsedFrame, ProtocolError, Result};
use socketcan::{CanSocket, Socket, EmbeddedFrame};
use std::time::Duration;

pub mod receiver;
pub mod recorder;

pub use receiver::CanReceiver;
pub use recorder::CanRecorder;

/// CAN interface configuration
#[derive(Debug, Clone)]
pub struct CanConfig {
    pub interface: String,
    pub buffer_size: usize,
    pub read_timeout: Duration,
}

impl Default for CanConfig {
    fn default() -> Self {
        Self {
            interface: "can0".to_string(),
            buffer_size: 1000,
            read_timeout: Duration::from_millis(100),
        }
    }
}

/// Open a CAN socket
pub fn open_can_socket(interface: &str) -> Result<CanSocket> {
    CanSocket::open(interface).map_err(|e| {
        ProtocolError::ParseError(format!("Failed to open CAN interface {}: {}", interface, e))
    })
}

/// CAN interface abstraction
pub trait CanInterface: Send + Sync {
    /// Read a frame from the interface
    fn read_frame(&mut self) -> Result<Option<CanFrame>>;
    
    /// Write a frame to the interface
    fn write_frame(&mut self, frame: &CanFrame) -> Result<()>;
}

/// Real CAN socket interface
pub struct RealCanInterface {
    socket: CanSocket,
}

impl RealCanInterface {
    pub fn new(interface: &str) -> Result<Self> {
        let socket = open_can_socket(interface)?;
        socket
            .set_read_timeout(Duration::from_millis(100))
            .map_err(|e| ProtocolError::ParseError(format!("Failed to set timeout: {}", e)))?;
        
        Ok(Self { socket })
    }
}

impl CanInterface for RealCanInterface {
    fn read_frame(&mut self) -> Result<Option<CanFrame>> {
        match self.socket.read_frame() {
            Ok(frame) => {
                use socketcan::EmbeddedFrame;
                let can_frame = CanFrame::new(
                    frame.id() as u32,
                    frame.data().to_vec(),
                );
                Ok(Some(can_frame))
            }
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => Ok(None),
            Err(e) => Err(ProtocolError::Io(e)),
        }
    }

    fn write_frame(&mut self, frame: &CanFrame) -> Result<()> {
        let can_frame = socketcan::CanFrame::new(
            frame.id,
            &frame.data,
            false,
            false,
        ).map_err(|e| ProtocolError::ParseError(format!("Invalid frame: {}", e)))?;
        
        self.socket
            .write_frame(&can_frame)
            .map_err(ProtocolError::Io)?;
        Ok(())
    }
}
EOF

# Fix 5: Add CSV error conversion
cat > src/export/mod.rs << 'EOF'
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
EOF

# Fix 6: Fix parser type annotation
sed -i '19s/message_type.type_name()/message_type.type_name() as \&str/' src/parser/mod.rs

echo "Fixes applied!"
