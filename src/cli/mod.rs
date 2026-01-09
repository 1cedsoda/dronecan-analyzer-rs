//! Command-line interface

use clap::{Parser, Subcommand};
use std::path::PathBuf;

pub mod commands;

pub use commands::{run_monitor, run_analyze, run_export, run_replay};

/// DroneCAN Message Parser and Analyzer
#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,

    /// Enable verbose logging
    #[arg(short, long, global = true)]
    pub verbose: bool,

    /// Log level (error, warn, info, debug, trace)
    #[arg(short, long, global = true, default_value = "info")]
    pub log_level: String,
}

#[derive(Subcommand, Debug)]
pub enum Commands {
    /// Monitor CAN bus in real-time
    Monitor {
        /// CAN interface name
        #[arg(short, long, default_value = "can0")]
        interface: String,

        /// Display mode (table, json, compact, detailed)
        #[arg(short, long, default_value = "table")]
        mode: String,

        /// Filter by node IDs (comma-separated)
        #[arg(long)]
        nodes: Option<String>,

        /// Filter by message types (comma-separated)
        #[arg(long)]
        types: Option<String>,

        /// Update interval in milliseconds
        #[arg(short, long, default_value = "100")]
        update_interval: u64,

        /// Record to file
        #[arg(short, long)]
        record: Option<PathBuf>,
    },

    /// Analyze log file
    Analyze {
        /// Input log file
        input: PathBuf,

        /// Output format (json, csv, text)
        #[arg(short, long, default_value = "text")]
        format: String,

        /// Output file (default: stdout)
        #[arg(short, long)]
        output: Option<PathBuf>,
    },

    /// Export messages from log file
    Export {
        /// Input log file
        input: PathBuf,

        /// Output file
        output: PathBuf,

        /// Export format (json, jsonl, csv, binary)
        #[arg(short, long, default_value = "json")]
        format: String,

        /// Filter by node IDs (comma-separated)
        #[arg(long)]
        nodes: Option<String>,

        /// Filter by message types (comma-separated)
        #[arg(long)]
        types: Option<String>,
    },

    /// Replay log file
    Replay {
        /// Input log file
        input: PathBuf,

        /// Replay speed (1.0 = real-time)
        #[arg(short, long, default_value = "1.0")]
        speed: f64,

        /// Display mode (table, json, compact, detailed)
        #[arg(short, long, default_value = "table")]
        mode: String,

        /// Filter by node IDs (comma-separated)
        #[arg(long)]
        nodes: Option<String>,

        /// Filter by message types (comma-separated)
        #[arg(long)]
        types: Option<String>,
    },
}
