//! Binary export functionality

use crate::{ExportError, ExportResult};
use dronecan_core::Message;
use std::fs::File;
use std::io::Write;
use std::path::Path;

pub fn export_binary<P: AsRef<Path>>(messages: &[Message], path: P) -> ExportResult<()> {
    let file = File::create(path)?;
    let data = serialize_binary(messages)?;
    std::io::copy(&mut data.as_slice(), &mut std::io::BufWriter::new(file))?;
    Ok(())
}

pub fn serialize_binary(messages: &[Message]) -> ExportResult<Vec<u8>> {
    bincode::serialize(messages)
        .map_err(|e| ExportError::Serialization(e.to_string()))
}
