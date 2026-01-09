//! # DroneCAN Core
//!
//! Core protocol implementation for DroneCAN (previously known as UAVCAN v0).
//! Provides zero-copy parsing, message types, and protocol primitives.

pub mod error;
pub mod message;
pub mod frame;
pub mod transfer;
pub mod types;

pub use error::{Error, Result};
pub use message::{Message, MessageType, Priority};
pub use frame::{CanFrame, FrameId};
pub use transfer::Transfer;

/// DroneCAN protocol constants
pub mod constants {
    /// Maximum CAN frame data length
    pub const MAX_CAN_FRAME_DATA_LENGTH: usize = 8;
    
    /// Maximum transfer payload length
    pub const MAX_TRANSFER_PAYLOAD_LENGTH: usize = 4096;
    
    /// Anonymous message node ID
    pub const ANONYMOUS_NODE_ID: u8 = 0;
    
    /// Broadcast node ID
    pub const BROADCAST_NODE_ID: u8 = 0;
    
    /// Maximum node ID
    pub const MAX_NODE_ID: u8 = 127;
    
    /// CRC-16-CCITT polynomial
    pub const CRC16_CCITT_POLY: u16 = 0x1021;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_constants() {
        assert_eq!(constants::MAX_CAN_FRAME_DATA_LENGTH, 8);
        assert_eq!(constants::MAX_NODE_ID, 127);
    }
}
