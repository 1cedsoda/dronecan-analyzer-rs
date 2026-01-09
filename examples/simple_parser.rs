//! Simple example of parsing DroneCAN messages

use dronecan_analyzer::parser::MessageParser;
use dronecan_analyzer::protocol::CanFrame;
use std::time::Duration;

fn main() {
    // Create a message parser with 1-second timeout
    let mut parser = MessageParser::new(Duration::from_secs(1));

    // Example CAN frames (NodeStatus message from node 42)
    let frames = vec![
        CanFrame::new(0x10E54500 | 42, vec![0x64, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x80]),
    ];

    println!("Parsing {} CAN frames...\n", frames.len());

    for frame in frames {
        println!("Frame ID: 0x{:08X}, Data: {:?}", frame.id, frame.data);

        // Parse the frame
        match frame.parse() {
            Ok(parsed) => {
                println!("  Parsed frame:");
                println!("    Priority: {}", parsed.frame_id.priority);
                println!("    Message type: {}", parsed.frame_id.message_type);
                println!("    Source node: {}", parsed.frame_id.source_node_id);

                // Process with parser
                if let Some(message) = parser.process_frame(parsed) {
                    println!("  Complete message:");
                    println!("    Type: {}", message.message_type.type_name());
                    println!("    Priority: {:?}", message.priority);
                    println!("    Node: {}", message.source_node_id);
                    println!("    Data: {:?}", message.message_type);
                }
            }
            Err(e) => {
                eprintln!("  Error parsing frame: {}", e);
            }
        }
        println!();
    }

    println!("In-progress transfers: {}", parser.in_progress_count());
}
