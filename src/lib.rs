//! DroneCAN Message Parser and Analyzer Library
//!
//! This library provides high-performance DroneCAN message parsing, analysis,
//! and export capabilities.
//!
//! # Examples
//!
//! ```rust,no_run
//! use dronecan_analyzer::protocol::CanFrame;
//! use dronecan_analyzer::parser::MessageParser;
//! use std::time::Duration;
//!
//! let mut parser = MessageParser::new(Duration::from_secs(1));
//! let frame = CanFrame::new(0x10E54500, vec![0x01, 0x02, 0x03, 0x80]);
//! 
//! if let Some(parsed) = frame.parse().ok() {
//!     if let Some(message) = parser.process_frame(parsed) {
//!         println!("Received message: {:?}", message);
//!     }
//! }
//! ```

pub mod protocol;
pub mod parser;
pub mod can_interface;
pub mod analyzer;
pub mod export;
pub mod monitor;

pub use protocol::{Message, MessageType, Priority, CanFrame};
pub use parser::{MessageParser, MessageFilter, FilterConfig};
pub use analyzer::{MessageAnalyzer, MessageStatistics};
pub use export::{ExportFormat, Exporter};
