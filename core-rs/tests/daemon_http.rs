//! End-to-end HTTP tests against a real in-process daemon (temp config, tiling disabled).

use hyprlandcypher::client;
use hyprlandcypher::config::Config;
use hyprlandcypher::state::AppState;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

fn free_port() -> u16 {
    let listener = TcpListener::bind(("127.0.0.1", 0)).expect("bind ephemeral port");
    listener.local_addr().unwrap().port().clamp(1024, 60000)
}

fn temp_dir(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "hypr-it-{tag}-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0)
    ));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

struct Response {
    status: u16,
    headers: String,
    body: String,
}

fn raw_request(port: u16, request: &str) -> Response {
    let mut stream = TcpStream::connect(("127.0.0.1", port)).expect("connect");
    stream.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
    stream.write_all(request.as_bytes()).unwrap();
    let mut raw = Vec::new();
    stream.read_to_end(&mut raw).unwrap();
    let text = String::from_utf8_lossy(&raw).to_string();
    let (head, body) = text.split_once("\r\n\r\n").unwrap_or((text.as_str(), ""));
    let status = head
        .split_whitespace()
        .nth(1)
        .and_then(|s| s.parse::<u16>().ok())
        .unwrap_or(0);
    Response { status, headers: head.to_ascii_lowercase(), body: body.to_string() }
}

fn get(port: u16, path: &str) -> Response {
    raw_request(
        port,
        &format!("GET {path} HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nConnection: close\r\n\r\n"),
    )
}

fn post(port: u16, body: &str, client_header: bool, content_type: &str) -> Response {
    let mut req = format!("POST /api/v1/command HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\n", body.len());
    if client_header {
        req.push_str("X-HyprlandCypher: 1\r\n");
    }
    req.push_str("Connection: close\r\n\r\n");
    req.push_str(body);
    raw_request(port, &req)
}

fn wait_for_port(port: u16) -> bool {
    let deadline = Instant::now() + Duration::from_secs(10);
    while Instant::now() < deadline {
        if TcpStream::connect(("127.0.0.1", port)).is_ok() {
            return true;
        }
        std::thread::sleep(Duration::from_millis(25));
    }
    false
}

fn manifest(rel: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join(rel)
}

#[test]
fn http_api_hardening_and_contract() {
    let port = free_port();
    let dir = temp_dir("http");
    let ui_dir = dir.join("ui");
    std::fs::create_dir_all(ui_dir.join("assets")).unwrap();
    std::fs::write(ui_dir.join("index.html"), "<!doctype html><html><body><div id=\"app\"></div></body></html>").unwrap();
    std::fs::write(ui_dir.join("assets/app.js"), "console.log('hypr');").unwrap();
    std::fs::write(dir.join("secret.txt"), "top-secret").unwrap();

    let cfg_path = dir.join("config.toml");
    let mut cfg = Config::default();
    cfg.tiling.enabled = false;
    cfg.server.port = port;
    std::fs::write(&cfg_path, cfg.to_toml()).unwrap();

    // Point the daemon at test assets and the repository data folders.
    std::env::set_var("HYPRLANDCYPHER_UI_DIR", &ui_dir);
    std::env::set_var("HYPRLANDCYPHER_THEMES_DIR", manifest("../themes"));
    std::env::set_var("HYPRLANDCYPHER_LOCALES_DIR", manifest("../locales"));

    let state: Arc<AppState> = AppState::new(cfg_path.clone(), Some(port));
    let server_state = Arc::clone(&state);
    std::thread::spawn(move || {
        let _ = hyprlandcypher::server::serve(server_state);
    });
    assert!(wait_for_port(port), "daemon did not start listening");

    // --- Static UI + security headers -------------------------------------
    let index = get(port, "/");
    assert_eq!(index.status, 200);
    assert!(index.headers.contains("content-security-policy: default-src 'self'"));
    assert!(index.headers.contains("object-src 'none'"));
    assert!(index.headers.contains("base-uri 'none'"));
    assert!(index.headers.contains("x-content-type-options: nosniff"));
    assert!(index.headers.contains("x-frame-options: deny"));
    assert!(index.body.contains("<div id=\"app\">"));

    let asset = get(port, "/assets/app.js");
    assert_eq!(asset.status, 200);
    assert!(asset.headers.contains("text/javascript"));
    assert!(asset.body.contains("console.log"));

    // Path traversal attempts are rejected and never expose files outside ui/.
    let traversal = get(port, "/../secret.txt");
    assert_eq!(traversal.status, 400);
    assert!(!traversal.body.contains("top-secret"));
    let nested = get(port, "/assets/../../secret.txt");
    assert!(nested.status == 400 || nested.status == 404);
    assert!(!nested.body.contains("top-secret"));
    let encoded = get(port, "/assets/%2e%2e/secret.txt");
    assert_eq!(encoded.status, 400);

    let missing = get(port, "/assets/nope.js");
    assert_eq!(missing.status, 404);
    let unknown_api = get(port, "/api/v1/does-not-exist");
    assert_eq!(unknown_api.status, 404);

    // --- Host validation (DNS rebinding / CSRF) ----------------------------
    let bad_host = raw_request(
        port,
        "GET /api/v1/state HTTP/1.1\r\nHost: evil.example\r\nConnection: close\r\n\r\n",
    );
    assert_eq!(bad_host.status, 403);
    let good_state = get(port, "/api/v1/state");
    assert_eq!(good_state.status, 200);
    let parsed: serde_json::Value = serde_json::from_str(&good_state.body).unwrap();
    assert_eq!(parsed["ok"], serde_json::json!(true));
    assert_eq!(parsed["data"]["version"], serde_json::json!(env!("CARGO_PKG_VERSION")));
    assert!(parsed["data"]["themes"].as_array().unwrap().len() >= 12);
    assert!(parsed["data"]["locales"].as_array().unwrap().len() >= 70);
    assert_eq!(parsed["data"]["config"]["tiling"]["enabled"], serde_json::json!(false));
    assert!(parsed["data"]["strings"]["app.name"].is_string());

    // --- Command endpoint hardening ----------------------------------------
    let no_header = post(port, r#"{"command":"state.get","args":{}}"#, false, "application/json");
    assert_eq!(no_header.status, 403);
    let wrong_ct = post(port, r#"{"command":"state.get","args":{}}"#, true, "text/plain");
    assert_eq!(wrong_ct.status, 403);
    let bad_json = post(port, "{not json", true, "application/json");
    assert_eq!(bad_json.status, 400);
    assert!(bad_json.body.contains("INVALID_ARGS"));

    let unknown = post(port, r#"{"command":"shell.exec","args":{"cmd":"whoami"}}"#, true, "application/json");
    assert_eq!(unknown.status, 400);
    assert!(unknown.body.contains("UNKNOWN_COMMAND"));

    let xss = post(
        port,
        r#"{"command":"notify","args":{"title":"<script>alert(1)</script>","body":"x"}}"#,
        true,
        "application/json",
    );
    assert_eq!(xss.status, 400);
    assert!(xss.body.contains("INVALID_ARGS"));

    let extra_key = post(
        port,
        r#"{"command":"state.get","args":{"inject":true}}"#,
        true,
        "application/json",
    );
    assert_eq!(extra_key.status, 400);

    let bad_theme = post(port, r#"{"command":"theme.set","args":{"id":"../evil"}}"#, true, "application/json");
    assert_eq!(bad_theme.status, 400);
    let missing_theme = post(port, r#"{"command":"theme.set","args":{"id":"no-such-theme"}}"#, true, "application/json");
    assert_eq!(missing_theme.status, 404);

    let notify = post(
        port,
        r#"{"command":"notify","args":{"title":"Build done","body":"Ready to test","level":"info"}}"#,
        true,
        "application/json",
    );
    assert_eq!(notify.status, 200);
    assert!(notify.body.contains("\"ok\":true"));

    let method_not_allowed = raw_request(
        port,
        &format!("DELETE / HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nConnection: close\r\n\r\n"),
    );
    assert_eq!(method_not_allowed.status, 405);

    // --- Typed Rust client (same path as the CLI) ---------------------------
    let status = client::call_command(port, "daemon.status", serde_json::json!({})).unwrap();
    assert_eq!(status["port"], serde_json::json!(port));
    let theme = client::call_command(port, "theme.set", serde_json::json!({ "id": "nord" })).unwrap();
    assert_eq!(theme["theme"]["id"], serde_json::json!("nord"));
    let locale = client::call_command(port, "locale.set", serde_json::json!({ "code": "fr" })).unwrap();
    assert_eq!(locale["locale"], serde_json::json!("fr"));
    let widgets = client::call_command(port, "widget.toggle", serde_json::json!({ "name": "matrix", "enabled": true })).unwrap();
    assert_eq!(widgets["widgets"]["matrix"], serde_json::json!(true));
    let layout = client::call_command(port, "layout.set", serde_json::json!({ "mode": "master" })).unwrap();
    assert_eq!(layout["layout"]["mode"], serde_json::json!("master"));
    assert!(client::call_command(port, "layout.set", serde_json::json!({ "mode": "spiral" })).is_err());
    let notif = client::call_command(port, "notify", serde_json::json!({ "title": "CLI", "body": "hello" })).unwrap();
    assert!(notif["id"].as_str().unwrap().starts_with('n'));
    let queried = client::call_command(port, "launcher.query", serde_json::json!({ "query": "note" })).unwrap();
    assert!(queried["results"].as_array().is_some());
    assert!(client::call_command(port, "launcher.launch", serde_json::json!({ "id": "missing-id" })).is_err());

    // --- Hot reload via command ---------------------------------------------
    let mut new_cfg = cfg.clone();
    new_cfg.tiling.enabled = false;
    new_cfg.tiling.mode = "master".into();
    new_cfg.theme = "dracula".into();
    new_cfg.gaps.inner = 18;
    std::fs::write(&cfg_path, new_cfg.to_toml()).unwrap();
    client::call_command(port, "config.reload", serde_json::json!({})).unwrap();
    let after = client::call_command(port, "state.get", serde_json::json!({})).unwrap();
    assert_eq!(after["theme"]["id"], serde_json::json!("dracula"));
    assert_eq!(after["config"]["gaps"]["inner"], serde_json::json!(18));

    // --- Server-Sent Events ---------------------------------------------------
    {
        let mut stream = TcpStream::connect(("127.0.0.1", port)).unwrap();
        stream.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
        write!(
            stream,
            "GET /api/v1/events HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nAccept: text/event-stream\r\n\r\n"
        )
        .unwrap();
        let mut buf = [0u8; 4096];
        let mut acc = String::new();
        let deadline = Instant::now() + Duration::from_secs(5);
        while Instant::now() < deadline && !(acc.contains("event: state") && acc.contains("activeWorkspace")) {
            match stream.read(&mut buf) {
                Ok(0) => break,
                Ok(n) => acc.push_str(&String::from_utf8_lossy(&buf[..n])),
                Err(_) => break,
            }
        }
        assert!(acc.contains("text/event-stream"), "SSE content type missing: {}", acc.chars().take(200).collect::<String>());
        assert!(acc.contains("event: state"), "SSE initial state event missing");
        assert!(acc.contains("activeWorkspace"), "state snapshot missing from SSE event");
        assert!(acc.contains("data: {"));
    }

    // Cleanup (no daemon.quit: it exits the process).
    let _ = std::fs::remove_dir_all(&dir);
}
