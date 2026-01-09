//! Basic message parsing example

use dronecan_core::{CanFrame, FrameId};
use dronecan_parser::Parser;

fn main() {
    println!("DroneCAN Basic Parsing Example\n");
    
    let mut parser = Parser::new();
    
    // Create a sample CAN frame (Node Status message)
    // Message Type ID: 341 (NodeStatus)
    // Source Node ID: 42
    // Priority: 4 (Normal)
    let frame_id = 0x107D552A; // Encoded CAN ID
    let data = vec![
        0x64, 0x00, 0x00, 0x00, // uptime = 100 seconds
        0x00,                   // health = OK
        0x00,                   // mode = Operational
        0x00,                   // sub_mode = 0
        0x00, 0x00,             // vendor_specific_status_code = 0
        0x01, 0x02,             // CRC (simplified)
        0x80,                   // Tail byte (start+end, transfer ID = 0)
    ];
    
    let id = FrameId::new(frame_id).expect("Valid frame ID");
    let frame = CanFrame::new(id, data);
    
    println!("Parsing CAN Frame:");
    println!("  ID: 0x{:08X}", frame.id.as_u32());
    println!("  Priority: {}", frame.id.priority());
    println!("  Source Node: {}", frame.id.source_node_id());
    println!("  Data Length: {}", frame.data.len());
    println!();
    
    match parser.parse_frame(&frame) {
        Ok(Some(message)) => {
            println!("Successfully parsed message:");
            println!("  Type: {}", message.message_type.name());
            println!("  Node ID: {}", message.source_node_id);
            println!("  Priority: {:?}", message.priority);
            println!("  Transfer ID: {}", message.transfer_id);
            println!("  Timestamp: {}", message.timestamp);
            println!();
            
            match &message.message_type {
                dronecan_core::message::MessageType::NodeStatus(status) => {
                    println!("  Node Status Details:");
                    println!("    Uptime: {} seconds", status.uptime_sec);
                    println!("    Health: {:?}", status.health);
                    println!("    Mode: {:?}", status.mode);
                }
                _ => println!("  (Other message type)"),
            }
        }
        Ok(None) => {
            println!("Frame is part of incomplete multi-frame transfer");
        }
        Err(e) => {
            eprintln!("Parse error: {}", e);
        }
    }
}
