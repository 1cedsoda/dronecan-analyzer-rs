//! DroneCAN Message Parser and Analyzer Tool
//! 
//! A high-performance tool for parsing, analyzing, and monitoring DroneCAN messages.

mod protocol;
mod parser;
mod can_interface;
mod analyzer;
mod export;
mod monitor;
mod cli;

use anyhow::Result;
use clap::Parser;
use cli::{Cli, Commands};
use tracing_subscriber::{fmt, prelude::*, EnvFilter};

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();

    // Setup logging
    let log_level = if cli.verbose {
        "debug"
    } else {
        &cli.log_level
    };

    tracing_subscriber::registry()
        .with(fmt::layer())
        .with(EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new(log_level)))
        .init();

    // Execute command
    match cli.command {
        Commands::Monitor {
            interface,
            mode,
            nodes,
            types,
            update_interval,
            record,
        } => {
            cli::run_monitor(interface, mode, nodes, types, update_interval, record).await?;
        }
        Commands::Analyze {
            input,
            format,
            output,
        } => {
            cli::run_analyze(input, format, output).await?;
        }
        Commands::Export {
            input,
            output,
            format,
            nodes,
            types,
        } => {
            cli::run_export(input, output, format, nodes, types).await?;
        }
        Commands::Replay {
            input,
            speed,
            mode,
            nodes,
            types,
        } => {
            cli::run_replay(input, speed, mode, nodes, types).await?;
        }
    }

    Ok(())
}
