//! Sample data generation command

use anyhow::Result;
use dronecan_core::message::*;
use dronecan_export::{Exporter, ExportFormat};
use std::path::PathBuf;
use tracing::info;

pub async fn run_generate(
    output: PathBuf,
    count: usize,
    num_nodes: usize,
) -> Result<()> {
    info!("Generating {} messages from {} nodes", count, num_nodes);
    
    let mut messages = Vec::new();
    
    for i in 0..count {
        let node_id = (i % num_nodes) as u8 + 1;
        let transfer_id = (i % 32) as u8;
        
        let message_type = match i % 5 {
            0 => MessageType::NodeStatus(NodeStatus {
                uptime_sec: i as u32,
                health: Health::Ok,
                mode: Mode::Operational,
                sub_mode: 0,
                vendor_specific_status_code: 0,
            }),
            1 => MessageType::GpsFix(GpsFix {
                timestamp_usec: (i * 1000) as u64,
                latitude_deg: 37.7749 + (i as f64 * 0.0001),
                longitude_deg: -122.4194 + (i as f64 * 0.0001),
                altitude_msl_m: 100.0 + (i as f32 * 0.1),
                altitude_ellipsoid_m: 100.0,
                velocity_ned: [1.0, 0.5, 0.0],
                sats_used: 12,
                status: GpsStatus::Fix3D,
                hdop: 1.2,
                vdop: 1.5,
            }),
            2 => MessageType::RawImu(RawImu {
                timestamp_usec: (i * 1000) as u64,
                integration_interval_usec: 1000,
                accelerometer: [0.1, 0.2, 9.81],
                gyroscope: [0.01, 0.02, 0.03],
                covariance: None,
            }),
            3 => MessageType::BatteryInfo(BatteryInfo {
                voltage: 12.6,
                current: 5.2,
                temperature: 25.0,
                state_of_charge_pct: 85.0,
                state_of_health_pct: 95.0,
                full_charge_capacity_wh: 100.0,
                remaining_capacity_wh: 85.0,
            }),
            _ => MessageType::ArrayCommand(ArrayCommand {
                commands: vec![0.5, 0.6, 0.7, 0.8],
            }),
        };
        
        let message = Message::new(
            Priority::Normal,
            node_id,
            message_type,
            transfer_id,
        );
        
        messages.push(message);
    }
    
    // Export to JSON Lines format
    let exporter = Exporter::new(ExportFormat::JsonLines);
    exporter.export(&messages, &output).await?;
    
    info!("Generated {} messages to {:?}", messages.len(), output);
    Ok(())
}
