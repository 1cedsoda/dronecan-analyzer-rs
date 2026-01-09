//! Message recording functionality

use dronecan_core::message::Message;
use std::path::PathBuf;
use std::sync::Arc;
use tokio::fs::File;
use tokio::io::{AsyncWriteExt, BufWriter};
use tokio::sync::mpsc;

/// Message recorder for logging to file
pub struct Recorder {
    file_path: PathBuf,
    tx: mpsc::Sender<Arc<Message>>,
}

impl Recorder {
    /// Create a new recorder
    pub async fn new(file_path: PathBuf) -> std::io::Result<Self> {
        let (tx, mut rx) = mpsc::channel::<Arc<Message>>(1000);
        
        let path = file_path.clone();
        tokio::spawn(async move {
            if let Err(e) = Self::writer_task(path, &mut rx).await {
                eprintln!("Recorder error: {}", e);
            }
        });
        
        Ok(Self { file_path, tx })
    }
    
    /// Record a message
    pub async fn record(&self, message: Arc<Message>) -> Result<(), mpsc::error::SendError<Arc<Message>>> {
        self.tx.send(message).await
    }
    
    /// Writer task
    async fn writer_task(
        path: PathBuf,
        rx: &mut mpsc::Receiver<Arc<Message>>,
    ) -> std::io::Result<()> {
        let file = File::create(path).await?;
        let mut writer = BufWriter::new(file);
        
        while let Some(message) = rx.recv().await {
            let json = serde_json::to_string(&*message)
                .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))?;
            writer.write_all(json.as_bytes()).await?;
            writer.write_all(b"\n").await?;
        }
        
        writer.flush().await?;
        Ok(())
    }
}
