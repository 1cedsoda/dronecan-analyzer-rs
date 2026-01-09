//! CLI command implementations

use crate::analyzer::MessageAnalyzer;
use crate::can_interface::{CanConfig, CanReceiver, CanRecorder};
use crate::export::{create_exporter, ExportFormat};
use crate::monitor::{DisplayMode, MonitorConfig, RealtimeMonitor};
use crate::parser::{FilterConfig, MessageFilter, MessageProcessor};
use crate::protocol::CanFrame;
use anyhow::{Context, Result};
use std::collections::HashSet;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::Path;
use std::time::Duration;
use tokio::sync::mpsc;
use tracing::{error, info};

/// Run monitor command
pub async fn run_monitor(
    interface: String,
    mode: String,
    nodes: Option<String>,
    types: Option<String>,
    update_interval: u64,
    record: Option<std::path::PathBuf>,
) -> Result<()> {
    info!("Starting DroneCAN monitor on interface: {}", interface);

    // Parse filter config
    let filter_config = parse_filter_config(nodes, types)?;
    let filter = if filter_config.node_ids.is_empty() && filter_config.message_types.is_empty() {
        None
    } else {
        Some(MessageFilter::new(filter_config))
    };

    // Setup CAN receiver
    let can_config = CanConfig {
        interface: interface.clone(),
        buffer_size: 1000,
        read_timeout: Duration::from_millis(100),
    };

    let mut receiver = CanReceiver::new(can_config).context("Failed to open CAN interface")?;

    // Setup recorder if specified
    let mut recorder = if let Some(ref path) = record {
        Some(CanRecorder::new(path).context("Failed to create recorder")?)
    } else {
        None
    };

    // Setup message processor
    let (mut processor, msg_receiver) = MessageProcessor::new(
        Duration::from_secs(1),
        filter,
        1000,
    );

    // Setup monitor
    let display_mode = DisplayMode::from_str(&mode).unwrap_or(DisplayMode::Table);
    let monitor_config = MonitorConfig {
        update_interval: Duration::from_millis(update_interval),
        display_mode,
        max_messages_displayed: 50,
    };
    let monitor = RealtimeMonitor::new(monitor_config);

    // Spawn processing task
    tokio::spawn(async move {
        while let Some(frame) = receiver.recv().await {
            // Record if enabled
            if let Some(ref mut rec) = recorder {
                if let Err(e) = rec.record(&frame) {
                    error!("Failed to record frame: {}", e);
                }
            }

            // Process frame
            if let Err(e) = processor.process_can_frame(frame).await {
                error!("Failed to process frame: {}", e);
            }
        }
    });

    // Run monitor
    monitor.run(msg_receiver).await?;

    Ok(())
}

/// Run analyze command
pub async fn run_analyze(
    input: std::path::PathBuf,
    format: String,
    output: Option<std::path::PathBuf>,
) -> Result<()> {
    info!("Analyzing log file: {:?}", input);

    let analyzer = MessageAnalyzer::new();
    let frames = load_log_file(&input)?;

    info!("Loaded {} frames from log file", frames.len());

    // Setup message processor
    let (mut processor, mut msg_receiver) = MessageProcessor::new(
        Duration::from_secs(1),
        None,
        10000,
    );

    // Process all frames
    tokio::spawn(async move {
        for frame in frames {
            if let Err(e) = processor.process_can_frame(frame).await {
                error!("Failed to process frame: {}", e);
            }
        }
    });

    // Collect and analyze messages
    while let Some(message) = msg_receiver.recv().await {
        analyzer.analyze(&message);
    }

    // Output results
    let stats = analyzer.get_statistics();
    let perf = analyzer.get_performance();

    let output_text = crate::monitor::display::format_statistics(&stats, &perf);

    if let Some(out_path) = output {
        std::fs::write(out_path, output_text)?;
    } else {
        println!("{}", output_text);
    }

    Ok(())
}

/// Run export command
pub async fn run_export(
    input: std::path::PathBuf,
    output: std::path::PathBuf,
    format: String,
    nodes: Option<String>,
    types: Option<String>,
) -> Result<()> {
    info!("Exporting log file: {:?} to {:?}", input, output);

    let export_format = ExportFormat::from_extension(&format)
        .context("Invalid export format")?;

    let mut exporter = create_exporter(&output, export_format)?;

    // Parse filter config
    let filter_config = parse_filter_config(nodes, types)?;
    let filter = if filter_config.node_ids.is_empty() && filter_config.message_types.is_empty() {
        None
    } else {
        Some(MessageFilter::new(filter_config))
    };

    let frames = load_log_file(&input)?;
    info!("Loaded {} frames from log file", frames.len());

    // Setup message processor
    let (mut processor, mut msg_receiver) = MessageProcessor::new(
        Duration::from_secs(1),
        filter,
        10000,
    );

    // Process frames
    tokio::spawn(async move {
        for frame in frames {
            if let Err(e) = processor.process_can_frame(frame).await {
                error!("Failed to process frame: {}", e);
            }
        }
    });

    // Export messages
    let mut count = 0;
    while let Some(message) = msg_receiver.recv().await {
        exporter.export_message(&message)?;
        count += 1;
    }

    exporter.flush()?;
    info!("Exported {} messages", count);

    Ok(())
}

/// Run replay command
pub async fn run_replay(
    input: std::path::PathBuf,
    speed: f64,
    mode: String,
    nodes: Option<String>,
    types: Option<String>,
) -> Result<()> {
    info!("Replaying log file: {:?} at {}x speed", input, speed);

    let frames = load_log_file(&input)?;
    info!("Loaded {} frames from log file", frames.len());

    // Parse filter config
    let filter_config = parse_filter_config(nodes, types)?;
    let filter = if filter_config.node_ids.is_empty() && filter_config.message_types.is_empty() {
        None
    } else {
        Some(MessageFilter::new(filter_config))
    };

    // Setup message processor
    let (mut processor, msg_receiver) = MessageProcessor::new(
        Duration::from_secs(1),
        filter,
        1000,
    );

    // Setup monitor
    let display_mode = DisplayMode::from_str(&mode).unwrap_or(DisplayMode::Table);
    let monitor_config = MonitorConfig {
        update_interval: Duration::from_millis(100),
        display_mode,
        max_messages_displayed: 50,
    };
    let monitor = RealtimeMonitor::new(monitor_config);

    // Spawn replay task
    tokio::spawn(async move {
        let mut last_timestamp = None;
        
        for frame in frames {
            // Calculate delay based on timestamps
            if let Some(last_ts) = last_timestamp {
                let delay = frame
                    .timestamp
                    .signed_duration_since(last_ts)
                    .to_std()
                    .unwrap_or(Duration::from_millis(0));
                
                let scaled_delay = delay.mul_f64(1.0 / speed);
                tokio::time::sleep(scaled_delay).await;
            }
            
            last_timestamp = Some(frame.timestamp);

            if let Err(e) = processor.process_can_frame(frame).await {
                error!("Failed to process frame: {}", e);
            }
        }
    });

    // Run monitor
    monitor.run(msg_receiver).await?;

    Ok(())
}

/// Parse filter configuration from CLI arguments
fn parse_filter_config(
    nodes: Option<String>,
    types: Option<String>,
) -> Result<FilterConfig> {
    let mut config = FilterConfig::default();

    if let Some(nodes_str) = nodes {
        config.node_ids = nodes_str
            .split(',')
            .filter_map(|s| s.trim().parse::<u8>().ok())
            .collect();
    }

    if let Some(types_str) = types {
        config.message_types = types_str
            .split(',')
            .map(|s| s.trim().to_string())
            .collect();
    }

    Ok(config)
}

/// Load frames from a log file
fn load_log_file<P: AsRef<Path>>(path: P) -> Result<Vec<CanFrame>> {
    let file = File::open(path)?;
    let reader = BufReader::new(file);
    let mut frames = Vec::new();

    for line in reader.lines() {
        let line = line?;
        if let Ok(frame) = serde_json::from_str::<CanFrame>(&line) {
            frames.push(frame);
        }
    }

    Ok(frames)
}
