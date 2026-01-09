//! Message payload decoders for specific message types

use dronecan_core::{Message, MessageType, types::*};
use bytes::Bytes;

pub struct MessageDecoder;

impl MessageDecoder {
    /// Decode a node status message
    pub fn decode_node_status(payload: &[u8]) -> Option<NodeStatus> {
        if payload.len() < 7 {
            return None;
        }

        let uptime_sec = u32::from_le_bytes([
            payload[0], payload[1], payload[2], payload[3]
        ]);
        
        let health = match payload[4] & 0x03 {
            0 => NodeHealth::Ok,
            1 => NodeHealth::Warning,
            2 => NodeHealth::Error,
            3 => NodeHealth::Critical,
            _ => return None,
        };

        let mode = match (payload[4] >> 2) & 0x07 {
            0 => NodeMode::Operational,
            1 => NodeMode::Initialization,
            2 => NodeMode::Maintenance,
            3 => NodeMode::SoftwareUpdate,
            7 => NodeMode::Offline,
            _ => return None,
        };

        let sub_mode = payload[5];
        let vendor_specific = u16::from_le_bytes([payload[6], payload[7]]);

        Some(NodeStatus {
            uptime_sec,
            health,
            mode,
            sub_mode,
            vendor_specific_status_code: vendor_specific,
        })
    }

    /// Decode a 3D vector (used for IMU, magnetometer, etc.)
    pub fn decode_vector3(payload: &[u8], offset: usize) -> Option<Vector3> {
        if payload.len() < offset + 12 {
            return None;
        }

        let x = f32::from_le_bytes([
            payload[offset], payload[offset + 1],
            payload[offset + 2], payload[offset + 3]
        ]);
        let y = f32::from_le_bytes([
            payload[offset + 4], payload[offset + 5],
            payload[offset + 6], payload[offset + 7]
        ]);
        let z = f32::from_le_bytes([
            payload[offset + 8], payload[offset + 9],
            payload[offset + 10], payload[offset + 11]
        ]);

        Some(Vector3 { x, y, z })
    }

    /// Generic decoder that attempts to decode based on message type
    pub fn decode(message: &Message) -> Option<DecodedPayload> {
        match message.message_type {
            MessageType::NodeStatus => {
                Self::decode_node_status(&message.payload).map(DecodedPayload::NodeStatus)
            }
            MessageType::Magnetometer | MessageType::Accelerometer | MessageType::Gyroscope => {
                Self::decode_vector3(&message.payload, 0).map(DecodedPayload::Vector3)
            }
            _ => None,
        }
    }
}

#[derive(Debug, Clone)]
pub enum DecodedPayload {
    NodeStatus(NodeStatus),
    Vector3(Vector3),
    Quaternion(Quaternion),
    ActuatorCommand(ActuatorCommand),
    Raw(Bytes),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_decode_node_status() {
        let payload = vec![
            0x64, 0x00, 0x00, 0x00, // uptime = 100
            0x00, // health=OK, mode=Operational
            0x00, // sub_mode
            0x00, 0x00, // vendor_specific
        ];

        let status = MessageDecoder::decode_node_status(&payload).unwrap();
        assert_eq!(status.uptime_sec, 100);
        assert_eq!(status.health, NodeHealth::Ok);
        assert_eq!(status.mode, NodeMode::Operational);
    }
}
