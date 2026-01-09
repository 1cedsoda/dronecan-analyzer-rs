//! DroneCAN protocol constants

/// Maximum CAN frame data length
pub const MAX_CAN_FRAME_DATA_LENGTH: usize = 8;

/// Maximum transfer payload length
pub const MAX_TRANSFER_PAYLOAD_LENGTH: usize = 4096;

/// Anonymous node ID
pub const ANONYMOUS_NODE_ID: u8 = 0;

/// Broadcast node ID
pub const BROADCAST_NODE_ID: u8 = 0;

/// Maximum node ID
pub const MAX_NODE_ID: u8 = 127;

/// Standard DroneCAN message type IDs
pub mod message_types {
    pub const NODE_STATUS: u16 = 341;
    pub const GPS_FIX: u16 = 1060;
    pub const GPS_FIX2: u16 = 1063;
    pub const IMU_DATA: u16 = 1000;
    pub const MAGNETIC_FIELD: u16 = 1001;
    pub const BAROMETRIC_PRESSURE: u16 = 1002;
    pub const ACTUATOR_COMMAND: u16 = 1010;
    pub const ESC_STATUS: u16 = 1034;
    pub const RC_INPUT: u16 = 1140;
    pub const BATTERY_INFO: u16 = 1092;
    pub const NAVIGATION_STATUS: u16 = 2000;
}

/// Transfer priority levels
pub const PRIORITY_EXCEPTIONAL: u8 = 0;
pub const PRIORITY_IMMEDIATE: u8 = 1;
pub const PRIORITY_FAST: u8 = 2;
pub const PRIORITY_HIGH: u8 = 3;
pub const PRIORITY_NOMINAL: u8 = 4;
pub const PRIORITY_LOW: u8 = 5;
pub const PRIORITY_SLOW: u8 = 6;
pub const PRIORITY_OPTIONAL: u8 = 7;
