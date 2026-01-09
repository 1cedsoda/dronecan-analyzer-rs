//! Log file replay command

use anyhow::Result;
use dronecan_analyzer::Replayer;
use std::path::PathBuf;
use tracing::info;

pub async fn run_replay(
    input: PathBuf,
    speed: f64,
    loop_playback: bool,
    interface: Option<String>,
) -> Result<()> {
    info!("Replaying log file: {:?} at {}x speed", input, speed);
    
    if loop_playback {
        info!("Loop mode enabled");
    }
    
    if let Some(iface) = &interface {
        info!("Sending to CAN interface: {}", iface);
    }
    
    let replayer = Replayer::new()
        .with_speed(speed)
        .with_loop(loop_playback);
    
    replayer.replay(input, |message| {
        println!("[{}] {}", 
            message.timestamp.format("%H:%M:%S%.3f"),
            message
        );
    }).await?;
    
    Ok(())
}
