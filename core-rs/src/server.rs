//! Loopback HTTP/SSE bridge between the daemon, the Svelte UI and the CLI.
//! Security: binds 127.0.0.1 only, validates Host, requires a custom header on POST,
//! serves read-only static files with path traversal guards and a strict CSP.

use crate::ipc;
use crate::state::AppState;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

/// Strict Content Security Policy sent on every response.
pub const CSP_HEADER: &str = "default-src 'self'; script-src 'self'; style-src 'self' 'unsafe-inline'; img-src 'self' data:; connect-src 'self'; font-src 'self'; object-src 'none'; base-uri 'none'; frame-ancestors 'none'; form-action 'none'";

const MAX_HEADER_BYTES: usize = 32 * 1024;
const MAX_BODY_BYTES: usize = 1024 * 1024;
const CLIENT_HEADER: &str = "x-hyprlandcypher";

struct Request {
    method: String,
    path: String,
    headers: Vec<(String, String)>,
    body: Vec<u8>,
}

impl Request {
    fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(name))
            .map(|(_, v)| v.as_str())
    }
}

fn reason(status: u16) -> &'static str {
    match status {
        200 => "OK",
        204 => "No Content",
        400 => "Bad Request",
        403 => "Forbidden",
        404 => "Not Found",
        405 => "Method Not Allowed",
        413 => "Payload Too Large",
        415 => "Unsupported Media Type",
        500 => "Internal Server Error",
        _ => "OK",
    }
}

fn send_headers(stream: &mut TcpStream, status: u16, content_type: &str, len: usize, extra: &[(&str, &str)]) -> std::io::Result<()> {
    let mut head = format!(
        "HTTP/1.1 {status} {}\r\nContent-Type: {content_type}\r\nContent-Length: {len}\r\nConnection: close\r\nContent-Security-Policy: {CSP_HEADER}\r\nX-Content-Type-Options: nosniff\r\nX-Frame-Options: DENY\r\nReferrer-Policy: no-referrer\r\nCache-Control: no-store\r\n",
        reason(status)
    );
    for (k, v) in extra {
        head.push_str(k);
        head.push_str(": ");
        head.push_str(v);
        head.push_str("\r\n");
    }
    head.push_str("\r\n");
    stream.write_all(head.as_bytes())
}

fn respond(stream: &mut TcpStream, status: u16, content_type: &str, body: &[u8], extra: &[(&str, &str)]) {
    let _ = send_headers(stream, status, content_type, body.len(), extra);
    let _ = stream.write_all(body);
    let _ = stream.flush();
}

fn respond_json(stream: &mut TcpStream, status: u16, value: &serde_json::Value) {
    let body = serde_json::to_vec(value).unwrap_or_else(|_| b"{\"ok\":false,\"error\":{\"code\":\"INTERNAL\",\"message\":\"Serialization error\"}}".to_vec());
    respond(stream, status, "application/json; charset=utf-8", &body, &[]);
}

fn read_request(stream: &mut TcpStream) -> Result<Request, u16> {
    let mut buf: Vec<u8> = Vec::with_capacity(4096);
    let mut chunk = [0u8; 4096];
    let header_end;
    loop {
        let n = stream.read(&mut chunk).map_err(|_| 400u16)?;
        if n == 0 {
            return Err(400);
        }
        buf.extend_from_slice(&chunk[..n]);
        if let Some(pos) = find_header_end(&buf) {
            header_end = pos;
            break;
        }
        if buf.len() > MAX_HEADER_BYTES {
            return Err(413);
        }
    }
    let head = String::from_utf8_lossy(&buf[..header_end]).to_string();
    let mut lines = head.split("\r\n");
    let request_line = lines.next().ok_or(400u16)?;
    let mut parts = request_line.split_whitespace();
    let method = parts.next().ok_or(400u16)?.to_ascii_uppercase();
    let target = parts.next().ok_or(400u16)?;
    let path = target.split(['?', '#']).next().unwrap_or("/").to_string();
    let mut headers = Vec::new();
    for line in lines {
        if let Some((k, v)) = line.split_once(':') {
            headers.push((k.trim().to_ascii_lowercase(), v.trim().to_string()));
        }
    }
    let content_length: usize = headers
        .iter()
        .find(|(k, _)| k == "content-length")
        .and_then(|(_, v)| v.parse().ok())
        .unwrap_or(0);
    if content_length > MAX_BODY_BYTES {
        return Err(413);
    }
    let body_start = header_end + 4;
    let mut body = buf[body_start..].to_vec();
    while body.len() < content_length {
        let n = stream.read(&mut chunk).map_err(|_| 400u16)?;
        if n == 0 {
            break;
        }
        body.extend_from_slice(&chunk[..n]);
        if body.len() > MAX_BODY_BYTES {
            return Err(413);
        }
    }
    body.truncate(content_length);
    Ok(Request { method, path, headers, body })
}

fn find_header_end(buf: &[u8]) -> Option<usize> {
    buf.windows(4).position(|w| w == b"\r\n\r\n")
}

fn host_allowed(host: Option<&str>, port: u16) -> bool {
    let Some(host) = host else { return false };
    let host = host.trim().to_ascii_lowercase();
    let p = port.to_string();
    host == format!("127.0.0.1:{p}")
        || host == format!("localhost:{p}")
        || host == format!("[::1]:{p}")
        || host == "127.0.0.1"
        || host == "localhost"
}

fn handle_command(stream: &mut TcpStream, state: &Arc<AppState>, req: &Request) {
    let client_ok = req.header(CLIENT_HEADER).map(|v| v == "1").unwrap_or(false);
    let content_ok = req
        .header("content-type")
        .map(|v| v.to_ascii_lowercase().starts_with("application/json"))
        .unwrap_or(false);
    if !client_ok || !content_ok {
        respond_json(
            stream,
            403,
            &ipc::error_response("INVALID_ARGS", "Missing JSON content type or X-HyprlandCypher header"),
        );
        return;
    }
    let body: serde_json::Value = match serde_json::from_slice(&req.body) {
        Ok(v) => v,
        Err(_) => {
            respond_json(stream, 400, &ipc::error_response("INVALID_ARGS", "Request body must be valid JSON"));
            return;
        }
    };
    let name = match body.get("command").and_then(|v| v.as_str()) {
        Some(n) => n,
        None => {
            respond_json(stream, 400, &ipc::error_response("INVALID_ARGS", "Missing \"command\""));
            return;
        }
    };
    let args = body.get("args").cloned().unwrap_or(serde_json::Value::Null);
    let parsed = match ipc::parse_command(name, &args) {
        Ok(cmd) => cmd,
        Err(err) => {
            let status = if err.code == "UNKNOWN_COMMAND" { 400 } else { 400 };
            respond_json(stream, status, &ipc::error_response(err.code, &err.message));
            return;
        }
    };
    match state.execute(parsed) {
        Ok(data) => respond_json(stream, 200, &ipc::ok_response(data)),
        Err(err) => {
            let status = match err.code {
                "NOT_FOUND" => 404,
                "INVALID_ARGS" | "UNKNOWN_COMMAND" => 400,
                "RATE_LIMITED" => 429,
                _ => 500,
            };
            respond_json(stream, status, &ipc::error_response(err.code, &err.message));
        }
    }
}

fn handle_events(stream: &mut TcpStream, state: &Arc<AppState>) {
    // SSE needs a persistent connection: write the headers directly (no "Connection: close").
    let head = format!(
        "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream; charset=utf-8\r\nCache-Control: no-store\r\nConnection: keep-alive\r\nContent-Security-Policy: {CSP_HEADER}\r\nX-Content-Type-Options: nosniff\r\nX-Frame-Options: DENY\r\nReferrer-Policy: no-referrer\r\n\r\n"
    );
    if stream.write_all(head.as_bytes()).is_err() {
        return;
    }
    let initial = match serde_json::to_string(&state.snapshot()) {
        Ok(json) => format!("retry: 3000\nevent: state\ndata: {json}\n\n"),
        Err(_) => "retry: 3000\n\n".to_string(),
    };
    if stream.write_all(initial.as_bytes()).is_err() {
        return;
    }
    let _ = stream.flush();
    let rx = state.subscribe();
    loop {
        match rx.recv_timeout(Duration::from_millis(15_000)) {
            Ok(ev) => {
                let frame = format!("event: {}\ndata: {}\n\n", ev.name, ev.data);
                if stream.write_all(frame.as_bytes()).is_err() {
                    break;
                }
                let _ = stream.flush();
            }
            Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {
                if stream.write_all(b": ping\n\n").is_err() {
                    break;
                }
                let _ = stream.flush();
            }
            Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => break,
        }
    }
    state.client_disconnected();
}

fn content_type_for(path: &Path) -> &'static str {
    match path.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase().as_str() {
        "html" | "htm" => "text/html; charset=utf-8",
        "js" | "mjs" => "text/javascript; charset=utf-8",
        "css" => "text/css; charset=utf-8",
        "json" => "application/json; charset=utf-8",
        "svg" => "image/svg+xml",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "webp" => "image/webp",
        "ico" => "image/x-icon",
        "woff2" => "font/woff2",
        "woff" => "font/woff",
        "txt" => "text/plain; charset=utf-8",
        "wasm" => "application/wasm",
        _ => "application/octet-stream",
    }
}

fn safe_relative_path(raw: &str) -> Option<PathBuf> {
    let decoded = raw.strip_prefix('/').unwrap_or(raw);
    let decoded = if decoded.is_empty() { "index.html" } else { decoded };
    if decoded.len() > 300 || decoded.contains('\\') || decoded.contains('%') || decoded.contains('\0') {
        return None;
    }
    if decoded.contains("..") || decoded.contains("//") {
        return None;
    }
    let mut path = PathBuf::new();
    for segment in decoded.split('/') {
        if segment.is_empty() || segment == "." || segment == ".." {
            return None;
        }
        if !segment.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_')) {
            return None;
        }
        path.push(segment);
    }
    Some(path)
}

const FALLBACK_HTML: &str = "<!doctype html><html lang=\"en\"><head><meta charset=\"utf-8\"><title>HyprlandCypher</title></head><body style=\"background:#0B0A12;color:#EDE9FF;font-family:Segoe UI,sans-serif;padding:40px\"><h1>HyprlandCypher daemon is running</h1><p>The user interface assets (ui/index.html) were not found next to the executable.</p><p>Reinstall HyprlandCypher or set the HYPRLANDCYPHER_UI_DIR environment variable.</p></body></html>";

fn handle_static(stream: &mut TcpStream, req: &Request, ui_dir: Option<&Path>) {
    let Some(rel) = safe_relative_path(&req.path) else {
        respond(stream, 400, "text/plain; charset=utf-8", b"Bad path", &[]);
        return;
    };
    let Some(dir) = ui_dir else {
        if req.path == "/" || req.path == "/index.html" {
            respond(stream, 200, "text/html; charset=utf-8", FALLBACK_HTML.as_bytes(), &[]);
        } else {
            respond(stream, 404, "text/plain; charset=utf-8", b"Not found", &[]);
        }
        return;
    };
    let full = dir.join(&rel);
    match std::fs::read(&full) {
        Ok(bytes) => {
            let ctype = content_type_for(&full);
            if req.method == "HEAD" {
                let _ = send_headers(stream, 200, ctype, bytes.len(), &[]);
            } else {
                respond(stream, 200, ctype, &bytes, &[]);
            }
        }
        Err(_) => respond(stream, 404, "text/plain; charset=utf-8", b"Not found", &[]),
    }
}

fn handle_connection(mut stream: TcpStream, state: Arc<AppState>, ui_dir: Option<PathBuf>) {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
    let _ = stream.set_write_timeout(Some(Duration::from_secs(10)));
    let _ = stream.set_nodelay(true);
    let req = match read_request(&mut stream) {
        Ok(req) => req,
        Err(status) => {
            let msg = if status == 413 { "Request too large" } else { "Bad request" };
            respond(&mut stream, status, "text/plain; charset=utf-8", msg.as_bytes(), &[]);
            return;
        }
    };
    let port = state.port();
    if !host_allowed(req.header("host"), port) {
        respond_json(&mut stream, 403, &ipc::error_response("INVALID_ARGS", "Host is not allowed"));
        return;
    }
    match (req.method.as_str(), req.path.as_str()) {
        ("GET", "/api/v1/state") => {
            let snapshot = state.snapshot();
            match serde_json::to_value(snapshot) {
                Ok(data) => respond_json(&mut stream, 200, &ipc::ok_response(data)),
                Err(_) => respond_json(&mut stream, 500, &ipc::error_response("INTERNAL", "Cannot build state")),
            }
        }
        ("GET", "/api/v1/events") => {
            let _ = stream.set_read_timeout(None);
            let _ = stream.set_write_timeout(None);
            handle_events(&mut stream, &state);
        }
        ("POST", "/api/v1/command") => handle_command(&mut stream, &state, &req),
        ("GET", _) | ("HEAD", _) => {
            if req.path.starts_with("/api/") {
                respond_json(&mut stream, 404, &ipc::error_response("NOT_FOUND", "Unknown API endpoint"));
            } else {
                handle_static(&mut stream, &req, ui_dir.as_deref());
            }
        }
        _ => respond_json(&mut stream, 405, &ipc::error_response("INVALID_ARGS", "Method not allowed")),
    }
}

/// Bind the loopback server and serve until the process exits.
pub fn serve(state: Arc<AppState>) -> Result<(), String> {
    let port = state.port();
    let addr = format!("127.0.0.1:{port}");
    let listener = TcpListener::bind(&addr).map_err(|e| format!("Cannot bind {addr}: {e}"))?;
    let ui_dir = crate::paths::ui_dir();
    eprintln!("HyprlandCypher v{} daemon listening on http://{addr}", crate::types::VERSION);
    match &ui_dir {
        Some(dir) => eprintln!("UI assets: {}", dir.display()),
        None => eprintln!("UI assets: not found (install ui/ next to the executable or set HYPRLANDCYPHER_UI_DIR)"),
    }
    eprintln!("Config: {}", state.config_path().display());
    for incoming in listener.incoming() {
        match incoming {
            Ok(stream) => {
                if state.is_shutting_down() {
                    break;
                }
                let state = Arc::clone(&state);
                let ui_dir = ui_dir.clone();
                std::thread::spawn(move || handle_connection(stream, state, ui_dir));
            }
            Err(_) => continue,
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn csp_contains_required_directives() {
        assert!(CSP_HEADER.contains("default-src 'self'"));
        assert!(CSP_HEADER.contains("object-src 'none'"));
        assert!(CSP_HEADER.contains("base-uri 'none'"));
        assert!(CSP_HEADER.contains("script-src 'self'"));
    }

    #[test]
    fn host_validation_is_strict() {
        assert!(host_allowed(Some("127.0.0.1:47820"), 47820));
        assert!(host_allowed(Some("localhost:47820"), 47820));
        assert!(host_allowed(Some("[::1]:47820"), 47820));
        assert!(!host_allowed(Some("evil.example:47820"), 47820));
        assert!(!host_allowed(Some("127.0.0.1:9999"), 47820));
        assert!(!host_allowed(None, 47820));
    }

    #[test]
    fn static_paths_block_traversal() {
        assert_eq!(safe_relative_path("/"), Some(PathBuf::from("index.html")));
        assert_eq!(safe_relative_path("/assets/index-abc.js"), Some(PathBuf::from("assets").join("index-abc.js")));
        assert!(safe_relative_path("/../secret").is_none());
        assert!(safe_relative_path("/assets/../../etc/passwd").is_none());
        assert!(safe_relative_path("/assets/%2e%2e/x").is_none());
        assert!(safe_relative_path("/assets\\evil").is_none());
        assert!(safe_relative_path("/assets/a b.js").is_none());
        assert!(safe_relative_path("//evil").is_none());
    }

    #[test]
    fn content_types_cover_ui_assets() {
        assert!(content_type_for(Path::new("index.html")).starts_with("text/html"));
        assert!(content_type_for(Path::new("a.js")).starts_with("text/javascript"));
        assert!(content_type_for(Path::new("a.css")).starts_with("text/css"));
        assert_eq!(content_type_for(Path::new("a.bin")), "application/octet-stream");
    }
}
