//! Asynchronous CAN frame receiver

use super::{CanConfig, CanInterface, RealCanInterface};
use crate::protocol::{CanFrame, ParsedFrame, Result};
use tokio::sync::mpsc;
use tokio::task;
use tracing::{debug, error, info};

/// Async CAN receiver
pub struct CanReceiver {
    receiver: mpsc::Receiver<CanFrame>,
    handle: Option<task::JoinHandle<()>>,
}

impl CanReceiver {
    /// Create a new CAN receiver
    pub fn new(config: CanConfig) -> Result<Self> {
        let (tx, rx) = mpsc::channel(config.buffer_size);
        
        let handle = task::spawn_blocking(move || {
            if let Err(e) = Self::receive_loop(config, tx) {
                error!("CAN receiver error: {}", e);
            }
        });

        Ok(Self {
            receiver: rx,
            handle: Some(handle),
        })
    }

    /// Receive loop running in blocking task
    fn receive_loop(config: CanConfig, tx: mpsc::Sender<CanFrame>) -> Result<()> {
        let mut interface = RealCanInterface::new(&config.interface)?;
        info!("CAN receiver started on interface: {}", config.interface);

        loop {
            match interface.read_frame() {
                Ok(Some(frame)) => {
                    debug!("Received CAN frame: {:08X}", frame.id);
                    if tx.blocking_send(frame).is_err() {
                        // Channel closed, exit loop
                        break;
                    }
                }
                Ok(None) => {
                    // Timeout, continue
                }
                Err(e) => {
                    error!("Error reading CAN frame: {}", e);
                }
            }
        }

        info!("CAN receiver stopped");
        Ok(())
    }

    /// Receive next frame
    pub async fn recv(&mut self) -> Option<CanFrame> {
        self.receiver.recv().await
    }

    /// Try to receive a frame without blocking
    pub fn try_recv(&mut self) -> Option<CanFrame> {
        self.receiver.try_recv().ok()
    }
}

impl Drop for CanReceiver {
    fn drop(&mut self) {
        if let Some(handle) = self.handle.take() {
            handle.abort();
        }
    }
}
