//! Error types for DroneCAN core operations

use thiserror::Error;

/// Result type alias for DroneCAN operations
pub type Result<T> = std::result::Result<T, Error>;

/// Error types for DroneCAN operations
#[derive(Error, Debug, Clone)]
pub enum Error {
    #[error("Invalid CAN frame: {0}")]
    InvalidFrame(String),
    
    #[error("Invalid message ID: {0}")]
    InvalidMessageId(u32),
    
    #[error("Invalid node ID: {0}")]
    InvalidNodeId(u8),
    
    #[error("Invalid transfer: {0}")]
    InvalidTransfer(String),
    
    #[error("Parse error: {0}")]
    ParseError(String),
    
    #[error("Buffer overflow: attempted to write {attempted} bytes, capacity {capacity}")]
    BufferOverflow { attempted: usize, capacity: usize },
    
    #[error("Incomplete transfer")]
    IncompleteTransfer,
    
    #[error("Transfer timeout")]
    TransferTimeout,
    
    #[error("CRC mismatch: expected {expected:04x}, got {actual:04x}")]
    CrcMismatch { expected: u16, actual: u16 },
    
    #[error("Unsupported message type: {0}")]
    UnsupportedMessageType(u16),
    
    #[error("IO error: {0}")]
    Io(String),
}

impl From<std::io::Error> for Error {
    fn from(err: std::io::Error) -> Self {
        Error::Io(err.to_string())
    }
}
