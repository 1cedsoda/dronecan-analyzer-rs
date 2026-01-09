//! Live monitoring command

use anyhow::Result;
use dronecan_core::{CanFrame, FrameId};
use dronecan_monitor::{Monitor, MonitorConfig, FilterCriteria};
use std::path::PathBuf;
use std::sync::Arc;
use tokio::time::{interval, Duration};
use tracing::{info, warn};

pub async fn run_monitor(
    interface: String,
    nodes: Option<String>,
    types: Option<String>,
    record: Option<PathBuf>,
    show_stats: bool,
) -> Result<()> {
    info!("Starting monitor on interface: {}", interface);
    
    let config = MonitorConfig::default();
    let mut monitor = Monitor::new(config);
    
    // Configure filter
    let mut criteria = FilterCriteria::new();
    
    if let Some(node_str) = nodes {
        let node_ids: Vec<u8> = node_str
            .split(',')
            .filter_map(|s| s.trim().parse().ok())
            .collect();
        info!("Filtering nodes: {:?}", node_ids);
        criteria = criteria.with_node_ids(node_ids);
    }
    
    if let Some(type_str) = types {
        let type_ids: Vec<u16> = type_str
            .split(',')
            .filter_map(|s| s.trim().parse().ok())
            .collect();
        info!("Filtering types: {:?}", type_ids);
        criteria = criteria.with_message_types(type_ids);
    }
    
    monitor.filter().update_criteria(criteria);
    
    // Set up message subscriber
    let mut rx = monitor.subscribe();
    
    // Spawn message display task
    let display_task = tokio::spawn(async move {
        while let Ok(message) = rx.recv().await {
            println!("[{}] {}", 
                message.timestamp.format("%H:%M:%S%.3f"),
                message
            );
        }
    });
    
    // Spawn statistics display task
    let stats_handle = if show_stats {
        let stats = Arc::clone(&monitor.statistics());
        Some(tokio::spawn(async move {
            let mut ticker = interval(Duration::from_secs(1));
            loop {
                ticker.tick().await;
                let summary = stats.summary();
                info!("Stats: {} msgs @ {:.2} Hz", 
                    summary.total_messages, 
                    summary.message_rate
                );
            }
        }))
    } else {
        None
    };
    
    // Simulate receiving frames (in real implementation, would use socketcan)
    info!("Monitoring... Press Ctrl+C to stop");
    warn!("Note: This is a simulated monitor. In production, integrate with socketcan crate.");
    
    // Simulate some messages for demonstration
    tokio::spawn(async move {
        let mut interval = interval(Duration::from_millis(100));
        for i in 0..100 {
            interval.tick().await;
            
            let id = FrameId::new(0x107D5500 | (i % 10)).unwrap();
            let data = vec![0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x80 | (i as u8 & 0x1F)];
            let frame = CanFrame::new(id, data);
            
            // In real implementation: monitor.process_frame(frame).await
        }
    });
    
    // Wait for Ctrl+C
    tokio::signal::ctrl_c().await?;
    info!("Shutting down...");
    
    display_task.abort();
    if let Some(handle) = stats_handle {
        handle.abort();
    }
    
    Ok(())
}
