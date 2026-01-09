//! Log file analysis command

use anyhow::Result;
use dronecan_analyzer::Analyzer;
use std::path::PathBuf;
use tracing::info;

pub async fn run_analyze(
    input: PathBuf,
    output: Option<PathBuf>,
    detailed: bool,
) -> Result<()> {
    info!("Analyzing log file: {:?}", input);
    
    let mut analyzer = Analyzer::new();
    let report = analyzer.analyze_file(&input).await?;
    
    if detailed {
        println!("{}", serde_json::to_string_pretty(&report)?);
    } else {
        println!("{}", report.to_text());
    }
    
    if let Some(output_path) = output {
        info!("Writing report to: {:?}", output_path);
        let json = serde_json::to_string_pretty(&report)?;
        tokio::fs::write(output_path, json).await?;
    }
    
    Ok(())
}
