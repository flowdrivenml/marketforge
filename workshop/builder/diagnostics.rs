//! Only complete, owned frame diagnostics cross the writer boundary.
use std::{
    io::{self, Write},
    time::Duration,
};
use tokio::sync::{mpsc, oneshot};

pub struct Diagnostics {
    pub frames: mpsc::Sender<String>,
    pub finished: oneshot::Receiver<io::Result<()>>,
}

impl Diagnostics {
    pub fn start() -> io::Result<Self> {
        let (frames, mut queue) = mpsc::channel::<String>(4);
        let (done, finished) = oneshot::channel();
        std::thread::Builder::new().spawn(move || {
            let mut write = || {
                let mut out = io::stdout().lock();
                while let Some(frame) = queue.blocking_recv() {
                    writeln!(out, "{frame}")?;
                }
                out.flush()
            };
            let _ = done.send(write());
        })?;
        Ok(Self { frames, finished })
    }

    pub async fn drain(self, summary: Option<String>) -> io::Result<()> {
        // A blocked pipe cannot hold the diagnostic executable open indefinitely.
        let drain = async move {
            if let Some(line) = summary {
                // A disconnected receiver reports its original I/O error below.
                let _ = self.frames.send(line).await;
            }
            drop(self.frames);
            self.finished.await.map_err(io::Error::other)?
        };
        tokio::time::timeout(Duration::from_secs(1), drain)
            .await
            .map_err(|_| io::Error::new(io::ErrorKind::TimedOut, "diagnostic drain"))?
    }
}
