//! Async monitoring example using Tokio

use dronecan_monitor::{Monitor, MonitorConfig, FilterCriteria};
use tokio::time::{interval, Duration};

#[tokio::main]
async fn main() {
    println!("DroneCAN Async Monitoring Example\n");
    
    // Create monitor with default configuration
    let config = MonitorConfig {
        channel_buffer_size: 1000,
        enable_stats: true,
        enable_recording: false,
        max_buffer_size: 10_000,
    };
    
    let monitor = Monitor::new(config);
    
    // Configure filter (optional)
    let criteria = FilterCriteria::new()
        .with_node_ids(vec![1, 2, 3])
        .with_min_priority(dronecan_core::message::Priority::High);
    
    monitor.filter().update_criteria(criteria);
    
    // Subscribe to messages
    let mut rx = monitor.subscribe();
    
    // Spawn task to display messages
    let display_task = tokio::spawn(async move {
        println!("Listening for messages (press Ctrl+C to stop)...\n");
        
        let mut count = 0;
        while let Ok(message) = rx.recv().await {
            count += 1;
            println!("[{}] Message #{}: {}", 
                message.timestamp.format("%H:%M:%S"),
                count,
                message
            );
            
            if count >= 10 {
                break;
            }
        }
    });
    
    // Spawn task to print statistics
    let stats = monitor.statistics();
    let stats_task = tokio::spawn(async move {
        let mut ticker = interval(Duration::from_secs(2));
        
        for _ in 0..5 {
            ticker.tick().await;
            let summary = stats.summary();
            println!("\n--- Statistics ---");
            println!("Total messages: {}", summary.total_messages);
            println!("Message rate: {:.2} Hz", summary.message_rate);
            println!("Unique nodes: {}", summary.unique_nodes);
            println!();
        }
    });
    
    // In a real application, you would process CAN frames here
    // For this example, we'll just wait for the tasks to complete
    
    let _ = tokio::join!(display_task, stats_task);
    
    println!("Example complete!");
}
