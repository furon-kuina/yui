use crate::ipc::protocol::IpcEvent;
use iced::futures::Stream;
use iced::Subscription;
use std::path::PathBuf;
use std::pin::Pin;

pub fn subscription(socket_path: PathBuf) -> Subscription<IpcEvent> {
    Subscription::run_with(socket_path, make_ipc_stream)
}

fn make_ipc_stream(path: &PathBuf) -> Pin<Box<dyn Stream<Item = IpcEvent> + Send>> {
    let path = path.clone();
    Box::pin(iced::stream::channel(100, async move |mut sender: iced::futures::channel::mpsc::Sender<IpcEvent>| {
        use iced::futures::SinkExt;
        use tokio::io::AsyncBufReadExt;

        if let Some(parent) = path.parent() {
            let _ = tokio::fs::create_dir_all(parent).await;
        }

        // Remove stale socket from previous run
        let _ = tokio::fs::remove_file(&path).await;

        let listener = match tokio::net::UnixListener::bind(&path) {
            Ok(l) => l,
            Err(e) => {
                tracing::error!("Failed to bind IPC socket at {}: {e}", path.display());
                loop {
                    tokio::time::sleep(std::time::Duration::from_secs(3600)).await;
                }
            }
        };

        tracing::info!("IPC server listening at {}", path.display());

        loop {
            match listener.accept().await {
                Ok((stream, _)) => {
                    let reader = tokio::io::BufReader::new(stream);
                    let mut lines = reader.lines();
                    while let Ok(Some(line)) = lines.next_line().await {
                        match serde_json::from_str::<IpcEvent>(&line) {
                            Ok(event) => {
                                let _ = sender.send(event).await;
                            }
                            Err(e) => {
                                tracing::warn!("Invalid IPC event: {e}");
                            }
                        }
                    }
                }
                Err(e) => {
                    tracing::warn!("IPC accept error: {e}");
                }
            }
        }
    }))
}
