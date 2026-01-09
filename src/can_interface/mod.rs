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
