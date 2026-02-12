use crate::ipc::protocol::IpcEvent;
use std::io::Write;
use std::path::PathBuf;

fn default_socket_path() -> PathBuf {
    if let Ok(runtime_dir) = std::env::var("XDG_RUNTIME_DIR") {
        return PathBuf::from(runtime_dir).join("yui").join("yui.sock");
    }
    PathBuf::from("/tmp/yui.sock")
}

pub fn send_event(event: &IpcEvent) -> Result<(), Box<dyn std::error::Error>> {
    let socket_path = default_socket_path();
    let mut stream = std::os::unix::net::UnixStream::connect(&socket_path).map_err(|e| {
        format!(
            "Failed to connect to yui at {}: {e}. Is yui running?",
            socket_path.display()
        )
    })?;

    let json = serde_json::to_string(event)?;
    writeln!(stream, "{json}")?;
    stream.flush()?;

    Ok(())
}
