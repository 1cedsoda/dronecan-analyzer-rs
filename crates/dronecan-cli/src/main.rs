//! DroneCAN Message Parser/Analyzer Tool
//!
//! A high-performance tool for parsing, monitoring, and analyzing DroneCAN messages.

use anyhow::Result;
use clap::{Parser, Subcommand};
use std::path::PathBuf;
use tracing::{info, Level};
use tracing_subscriber::FmtSubscriber;

mod commands;
mod interface;

use commands::*;

#[derive(Parser)]
#[command(name = "dronecan")]
#[command(author = "Philipp")]
#[command(version = "0.1.0")]
#[command(about = "DroneCAN Message Parser/Analyzer Tool", long_about = None)]
struct Cli {
    /// Verbosity level (-v, -vv, -vvv)
    #[arg(short, long, action = clap::ArgAction::Count)]
    verbose: u8,
    
    /// Output format (text, json)
    #[arg(short, long, default_value = "text")]
    format: String,
    
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Monitor live DroneCAN messages
    Monitor {
        /// CAN interface (e.g., can0, vcan0)
        #[arg(short, long, default_value = "can0")]
        interface: String,
        
        /// Filter by node IDs (comma-separated)
        #[arg(short, long)]
        nodes: Option<String>,
        
        /// Filter by message type IDs (comma-separated)
        #[arg(short = 't', long)]
        types: Option<String>,
        
        /// Enable recording to file
        #[arg(short, long)]
        record: Option<PathBuf>,
        
        /// Show statistics
        #[arg(short, long)]
        stats: bool,
    },
    
    /// Analyze a log file
    Analyze {
        /// Input log file
        #[arg(value_name = "FILE")]
        input: PathBuf,
        
        /// Output report file (optional)
        #[arg(short, long)]
        output: Option<PathBuf>,
        
        /// Generate detailed report
        #[arg(short, long)]
        detailed: bool,
    },
    
    /// Replay a log file
    Replay {
        /// Input log file
        #[arg(value_name = "FILE")]
        input: PathBuf,
        
        /// Playback speed multiplier
        #[arg(short, long, default_value = "1.0")]
        speed: f64,
        
        /// Loop playback
        #[arg(short, long)]
        loop_playback: bool,
        
        /// CAN interface to send to (optional)
        #[arg(short, long)]
        interface: Option<String>,
    },
    
    /// Export messages to different formats
    Export {
        /// Input log file
        #[arg(value_name = "INPUT")]
        input: PathBuf,
        
        /// Output file
        #[arg(value_name = "OUTPUT")]
        output: PathBuf,
        
        /// Export format (json, jsonl, csv, binary)
        #[arg(short, long, default_value = "json")]
        format: String,
        
        /// Filter by node IDs
        #[arg(short, long)]
        nodes: Option<String>,
        
        /// Filter by message type IDs
        #[arg(short = 't', long)]
        types: Option<String>,
    },
    
    /// Generate sample data for testing
    Generate {
        /// Output file
        #[arg(value_name = "OUTPUT")]
        output: PathBuf,
        
        /// Number of messages to generate
        #[arg(short, long, default_value = "1000")]
        count: usize,
        
        /// Number of simulated nodes
        #[arg(short, long, default_value = "5")]
        nodes: usize,
    },
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();
    
    // Initialize logging
    let log_level = match cli.verbose {
        0 => Level::INFO,
        1 => Level::DEBUG,
        _ => Level::TRACE,
    };
    
    let subscriber = FmtSubscriber::builder()
        .with_max_level(log_level)
        .with_target(false)
        .with_thread_ids(false)
        .with_file(false)
        .with_line_number(false)
        .compact()
        .finish();
    
    tracing::subscriber::set_global_default(subscriber)?;
    
    info!("DroneCAN Analyzer v{}", env!("CARGO_PKG_VERSION"));
    
    // Execute command
    match cli.command {
        Commands::Monitor {
            interface,
            nodes,
            types,
            record,
            stats,
        } => {
            monitor::run_monitor(interface, nodes, types, record, stats).await?;
        }
        
        Commands::Analyze {
            input,
            output,
            detailed,
        } => {
            analyze::run_analyze(input, output, detailed).await?;
        }
        
        Commands::Replay {
            input,
            speed,
            loop_playback,
            interface,
        } => {
            replay::run_replay(input, speed, loop_playback, interface).await?;
        }
        
        Commands::Export {
            input,
            output,
            format,
            nodes,
            types,
        } => {
            export::run_export(input, output, format, nodes, types).await?;
        }
        
        Commands::Generate {
            output,
            count,
            nodes,
        } => {
            generate::run_generate(output, count, nodes).await?;
        }
    }
    
    Ok(())
}
