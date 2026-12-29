//! Minimal loopback HTTP client used by the CLI (zero extra dependencies)
//! and helper to open the UI in an Edge/Chrome app window.

use serde_json::Value;
use std::io::{Read, Write};
use std::net::TcpStream;
use std::path::PathBuf;
use std::time::Duration;

/// Send one whitelisted command to a running daemon and return the response envelope.
pub fn api_command(port: u16, command: &str, args: Value) -> Result<Value, String> {
    let body = serde_json::json!({ "command": command, "args": args }).to_string();
    let request = format!(
        "POST /api/v1/command HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nContent-Type: application/json\r\nX-HyprlandCypher: 1\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
    let mut stream = TcpStream::connect(("127.0.0.1", port))
        .map_err(|_| format!("Daemon is not reachable on port {port}. Start it with: HyprlandCypher.exe"))?;
    let _ = stream.set_read_timeout(Some(Duration::from_secs(10)));
    let _ = stream.set_write_timeout(Some(Duration::from_secs(5)));
    stream.write_all(request.as_bytes()).map_err(|e| format!("Cannot send request: {e}"))?;
    let mut raw = Vec::new();
    stream.read_to_end(&mut raw).map_err(|e| format!("Cannot read response: {e}"))?;
    let text = String::from_utf8_lossy(&raw);
    let (_, body) = text
        .split_once("\r\n\r\n")
        .ok_or_else(|| "Malformed response from daemon".to_string())?;
    serde_json::from_str(body.trim()).map_err(|e| format!("Invalid JSON from daemon: {e}"))
}

/// Route a config command name to the running daemon (convenience for tests/tools).
pub fn call_command(port: u16, command: &str, args: Value) -> Result<Value, String> {
    let envelope = api_command(port, command, args)?;
    if envelope.get("ok").and_then(Value::as_bool) == Some(true) {
        Ok(envelope.get("data").cloned().unwrap_or(Value::Null))
    } else {
        let message = envelope
            .get("error")
            .and_then(|e| e.get("message"))
            .and_then(Value::as_str)
            .unwrap_or("Request failed");
        Err(message.to_string())
    }
}

fn browser_candidates() -> Vec<PathBuf> {
    let mut out = Vec::new();
    for var in ["ProgramFiles(x86)", "ProgramFiles", "LOCALAPPDATA"] {
        if let Ok(base) = std::env::var(var) {
            let base = PathBuf::from(base);
            out.push(base.join("Microsoft\\Edge\\Application\\msedge.exe"));
            out.push(base.join("Google\\Chrome\\Application\\chrome.exe"));
            out.push(base.join("Chromium\\Application\\chrome.exe"));
        }
    }
    out
}

/// Open the HyprlandCypher UI in a dedicated Edge/Chrome app window. Falls back to the
/// default browser when neither browser is installed.
pub fn open_ui(port: u16) -> Result<(), String> {
    let url = format!("http://127.0.0.1:{port}/");
    for browser in browser_candidates() {
        if browser.is_file() {
            std::process::Command::new(&browser)
                .args([format!("--app={url}"), "--window-size=1600,900".to_string()])
                .spawn()
                .map_err(|e| format!("Cannot start browser: {e}"))?;
            return Ok(());
        }
    }
    #[cfg(windows)]
    {
        std::process::Command::new("cmd")
            .args(["/C", "start", "", &url])
            .spawn()
            .map_err(|e| format!("Cannot open browser: {e}"))?;
        Ok(())
    }
    #[cfg(not(windows))]
    {
        Err("No browser found to open the UI".to_string())
    }
}
