//! Export command

use anyhow::{Result, anyhow};
use dronecan_export::{Exporter, ExportFormat, import_messages};
use std::path::PathBuf;
use tracing::info;

pub async fn run_export(
    input: PathBuf,
    output: PathBuf,
    format: String,
    nodes: Option<String>,
    types: Option<String>,
) -> Result<()> {
    info!("Exporting {:?} to {:?}", input, output);
    
    let export_format = match format.to_lowercase().as_str() {
        "json" => ExportFormat::Json,
        "jsonl" | "jsonlines" => ExportFormat::JsonLines,
        "csv" => ExportFormat::Csv,
        "binary" | "bin" => ExportFormat::Binary,
        _ => return Err(anyhow!("Unsupported format: {}", format)),
    };
    
    // Load messages
    let mut messages = import_messages(&input).await?;
    
    // Apply filters
    if let Some(node_str) = nodes {
        let node_ids: Vec<u8> = node_str
            .split(',')
            .filter_map(|s| s.trim().parse().ok())
            .collect();
        messages.retain(|m| node_ids.contains(&m.source_node_id));
        info!("Filtered to {} nodes, {} messages remaining", 
            node_ids.len(), messages.len());
    }
    
    if let Some(type_str) = types {
        let type_ids: Vec<u16> = type_str
            .split(',')
            .filter_map(|s| s.trim().parse().ok())
            .collect();
        messages.retain(|m| type_ids.contains(&m.message_type.type_id()));
        info!("Filtered to {} types, {} messages remaining", 
            type_ids.len(), messages.len());
    }
    
    // Export
    let exporter = Exporter::new(export_format);
    exporter.export(&messages, &output).await?;
    
    info!("Exported {} messages to {:?}", messages.len(), output);
    Ok(())
}
