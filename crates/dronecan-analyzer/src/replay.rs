//! Log file replay functionality

use dronecan_core::message::Message;
use std::path::Path;
use std::time::Duration;
use tokio::fs::File;
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::time::sleep;

/// Replayer for DroneCAN log files
pub struct Replayer {
    speed_multiplier: f64,
    loop_playback: bool,
}

impl Replayer {
    pub fn new() -> Self {
        Self {
            speed_multiplier: 1.0,
            loop_playback: false,
        }
    }
    
    pub fn with_speed(mut self, multiplier: f64) -> Self {
        self.speed_multiplier = multiplier;
        self
    }
    
    pub fn with_loop(mut self, enable: bool) -> Self {
        self.loop_playback = enable;
        self
    }
    
    /// Replay a log file
    pub async fn replay<P, F>(&self, path: P, mut callback: F) -> std::io::Result<()>
    where
        P: AsRef<Path>,
        F: FnMut(Message),
    {
        loop {
            let file = File::open(&path).await?;
            let reader = BufReader::new(file);
            let mut lines = reader.lines();
            
            let mut last_timestamp: Option<chrono::DateTime<chrono::Utc>> = None;
            
            while let Some(line) = lines.next_line().await? {
                if let Ok(message) = serde_json::from_str::<Message>(&line) {
                    // Calculate delay based on timestamps
                    if let Some(last_ts) = last_timestamp {
                        let delay = message.timestamp.signed_duration_since(last_ts);
                        let delay_ms = (delay.num_milliseconds() as f64 / self.speed_multiplier) as u64;
                        if delay_ms > 0 {
                            sleep(Duration::from_millis(delay_ms)).await;
                        }
                    }
                    
                    last_timestamp = Some(message.timestamp);
                    callback(message);
                }
            }
            
            if !self.loop_playback {
                break;
            }
        }
        
        Ok(())
    }
}

impl Default for Replayer {
    fn default() -> Self {
        Self::new()
    }
}
