//! Example of exporting messages to different formats

use dronecan_core::{Message, MessageType};
use dronecan_export::{ExportFormat, Exporter};
use bytes::Bytes;
use chrono::Utc;

fn main() {
    println!("DroneCAN Export Demo\n");

    // Create sample messages
    let messages: Vec<Message> = (0..5)
        .map(|i| Message {
            message_type: MessageType::NodeStatus,
            priority: 16,
            source_node_id: 42 + i,
            destination_node_id: None,
            transfer_id: i as u8,
            payload: Bytes::from(vec![i as u8, 0, 0, 0, 0, 0, 0]),
            timestamp: Utc::now(),
        })
        .collect();

    println!("Generated {} sample messages\n", messages.len());

    // Export to JSON
    println!("📄 Exporting to JSON...");
    let exporter = Exporter::new(ExportFormat::Json);
    exporter.export_to_file(&messages, "/tmp/messages.json").unwrap();
    println!("✅ Exported to /tmp/messages.json");

    // Export to CSV
    println!("\n📊 Exporting to CSV...");
    let exporter = Exporter::new(ExportFormat::Csv);
    exporter.export_to_file(&messages, "/tmp/messages.csv").unwrap();
    println!("✅ Exported to /tmp/messages.csv");

    // Export to binary
    println!("\n💾 Exporting to Binary...");
    let exporter = Exporter::new(ExportFormat::Binary);
    exporter.export_to_file(&messages, "/tmp/messages.bin").unwrap();
    println!("✅ Exported to /tmp/messages.bin");

    println!("\n✅ All exports complete!");
}
