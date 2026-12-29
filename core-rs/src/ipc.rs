//! IPC command whitelist and strict argument validation.
//! Mirrors `shared-ts/src/protocol.ts`; anything outside the whitelist is rejected.

use serde_json::Value;

pub const TITLE_MAX: usize = 200;
pub const BODY_MAX: usize = 2000;
pub const QUERY_MAX: usize = 100;
pub const ID_TEXT_MAX: usize = 100;
pub const DATA_URL_MAX: usize = 2_000_000;

/// Every command the daemon accepts, in protocol order.
pub const WHITELIST: [&str; 24] = [
    "state.get",
    "daemon.status",
    "daemon.quit",
    "config.reload",
    "theme.list",
    "theme.set",
    "locale.list",
    "locale.set",
    "layout.set",
    "layout.cycle",
    "tiling.toggle",
    "tile.now",
    "window.list",
    "window.focus",
    "window.close",
    "workspace.switch",
    "scratchpad.toggle",
    "widget.toggle",
    "widget.setImage",
    "notify",
    "notification.clear",
    "launcher.query",
    "launcher.launch",
    "audio.levels",
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    StateGet,
    DaemonStatus,
    DaemonQuit,
    ConfigReload,
    ThemeList,
    ThemeSet { id: String },
    LocaleList,
    LocaleSet { code: String },
    LayoutSet { mode: String },
    LayoutCycle,
    TilingToggle,
    TileNow,
    WindowList,
    WindowFocus { id: i64 },
    WindowClose { id: i64 },
    WorkspaceSwitch { id: u32 },
    ScratchpadToggle { slot: u32 },
    WidgetToggle { name: String, enabled: bool },
    WidgetSetImage { data_url: String },
    Notify { title: String, body: String, level: String },
    NotificationClear,
    LauncherQuery { query: String },
    LauncherLaunch { id: String },
    AudioLevels,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IpcError {
    pub code: &'static str,
    pub message: String,
}

impl IpcError {
    pub fn unknown_command() -> Self {
        Self { code: "UNKNOWN_COMMAND", message: "Command is not in the whitelist".into() }
    }
    pub fn invalid(message: impl Into<String>) -> Self {
        Self { code: "INVALID_ARGS", message: message.into() }
    }
    pub fn not_found(message: impl Into<String>) -> Self {
        Self { code: "NOT_FOUND", message: message.into() }
    }
    pub fn internal(message: impl Into<String>) -> Self {
        Self { code: "INTERNAL", message: message.into() }
    }
}

type Args = serde_json::Map<String, Value>;

fn check_keys(args: &Args, allowed: &[&str], required: &[&str]) -> Result<(), IpcError> {
    for key in args.keys() {
        if !allowed.contains(&key.as_str()) {
            return Err(IpcError::invalid(format!(
                "Unexpected argument \"{}\"",
                key.chars().take(40).collect::<String>()
            )));
        }
    }
    for key in required {
        if !args.contains_key(*key) {
            return Err(IpcError::invalid(format!("Missing argument \"{key}\"")));
        }
    }
    Ok(())
}

fn no_args(args: &Args) -> Result<(), IpcError> {
    check_keys(args, &[], &[])
}

fn has_control(text: &str) -> bool {
    text.chars().any(|c| c.is_control())
}

/// Free text argument: string, trimmed, length-capped, no markup characters.
fn text_arg(args: &Args, field: &str, max_len: usize, allow_empty: bool) -> Result<String, IpcError> {
    let value = args.get(field).ok_or_else(|| IpcError::invalid(format!("Missing argument \"{field}\"")))?;
    let s = value.as_str().ok_or_else(|| IpcError::invalid(format!("\"{field}\" must be a string")))?;
    let text = s.trim();
    if !allow_empty && text.is_empty() {
        return Err(IpcError::invalid(format!("\"{field}\" must not be empty")));
    }
    if text.chars().count() > max_len {
        return Err(IpcError::invalid(format!("\"{field}\" is too long (max {max_len})")));
    }
    if text.contains('<') || text.contains('>') {
        return Err(IpcError::invalid(format!("\"{field}\" must not contain markup characters")));
    }
    if has_control(text) {
        return Err(IpcError::invalid(format!("\"{field}\" contains control characters")));
    }
    Ok(text.to_string())
}

fn id_arg(args: &Args, field: &str) -> Result<i64, IpcError> {
    let value = args.get(field).ok_or_else(|| IpcError::invalid(format!("Missing argument \"{field}\"")))?;
    match value.as_i64() {
        Some(n) if n > 0 && n <= 9_007_199_254_740_991 => Ok(n),
        _ => Err(IpcError::invalid(format!("\"{field}\" must be a positive integer"))),
    }
}

fn mode_arg(args: &Args) -> Result<String, IpcError> {
    let mode = text_arg(args, "mode", 16, false)?;
    if mode == "dwindle" || mode == "master" {
        Ok(mode)
    } else {
        Err(IpcError::invalid("\"mode\" must be \"dwindle\" or \"master\""))
    }
}

fn single_arg<'a>(args: &'a Args, field: &str) -> Result<&'a Value, IpcError> {
    check_keys(args, &[field], &[field])?;
    args.get(field).ok_or_else(|| IpcError::invalid(format!("Missing argument \"{field}\"")))
}

/// Validate a command name and its arguments against the whitelist and per-command rules.
pub fn parse_command(name: &str, raw_args: &Value) -> Result<Command, IpcError> {
    if !WHITELIST.contains(&name) {
        return Err(IpcError::unknown_command());
    }
    let args = match raw_args {
        Value::Null => Args::new(),
        Value::Object(map) => map.clone(),
        _ => return Err(IpcError::invalid("Arguments must be a JSON object")),
    };
    match name {
        "state.get" => no_args(&args).map(|_| Command::StateGet),
        "daemon.status" => no_args(&args).map(|_| Command::DaemonStatus),
        "daemon.quit" => no_args(&args).map(|_| Command::DaemonQuit),
        "config.reload" => no_args(&args).map(|_| Command::ConfigReload),
        "theme.list" => no_args(&args).map(|_| Command::ThemeList),
        "locale.list" => no_args(&args).map(|_| Command::LocaleList),
        "layout.cycle" => no_args(&args).map(|_| Command::LayoutCycle),
        "tiling.toggle" => no_args(&args).map(|_| Command::TilingToggle),
        "tile.now" => no_args(&args).map(|_| Command::TileNow),
        "window.list" => no_args(&args).map(|_| Command::WindowList),
        "notification.clear" => no_args(&args).map(|_| Command::NotificationClear),
        "audio.levels" => no_args(&args).map(|_| Command::AudioLevels),
        "theme.set" => {
            let v = single_arg(&args, "id")?;
            let id = v.as_str().map(crate::sanitize::theme_id).unwrap_or_default();
            if id.is_empty() {
                return Err(IpcError::invalid("\"id\" must match ^[a-z0-9-]{1,40}$"));
            }
            Ok(Command::ThemeSet { id })
        }
        "locale.set" => {
            let v = single_arg(&args, "code")?;
            let code = v.as_str().map(crate::sanitize::locale_code).unwrap_or_default();
            if code.is_empty() {
                return Err(IpcError::invalid("\"code\" must be a locale code like en or pt-BR"));
            }
            Ok(Command::LocaleSet { code })
        }
        "layout.set" => {
            check_keys(&args, &["mode"], &["mode"])?;
            Ok(Command::LayoutSet { mode: mode_arg(&args)? })
        }
        "window.focus" => {
            check_keys(&args, &["id"], &["id"])?;
            Ok(Command::WindowFocus { id: id_arg(&args, "id")? })
        }
        "window.close" => {
            check_keys(&args, &["id"], &["id"])?;
            Ok(Command::WindowClose { id: id_arg(&args, "id")? })
        }
        "workspace.switch" => {
            check_keys(&args, &["id"], &["id"])?;
            let id = id_arg(&args, "id")?;
            if !(1..=10).contains(&id) {
                return Err(IpcError::invalid("\"id\" must be between 1 and 10"));
            }
            Ok(Command::WorkspaceSwitch { id: id as u32 })
        }
        "scratchpad.toggle" => {
            check_keys(&args, &["slot"], &["slot"])?;
            let slot = id_arg(&args, "slot")?;
            if !(1..=9).contains(&slot) {
                return Err(IpcError::invalid("\"slot\" must be between 1 and 9"));
            }
            Ok(Command::ScratchpadToggle { slot: slot as u32 })
        }
        "widget.toggle" => {
            check_keys(&args, &["name", "enabled"], &["name", "enabled"])?;
            let name = args.get("name").and_then(Value::as_str).unwrap_or("");
            if !crate::config::WIDGET_NAMES.contains(&name) {
                return Err(IpcError::invalid(format!(
                    "\"name\" must be one of: {}",
                    crate::config::WIDGET_NAMES.join(", ")
                )));
            }
            let enabled = args
                .get("enabled")
                .and_then(Value::as_bool)
                .ok_or_else(|| IpcError::invalid("\"enabled\" must be a boolean"))?;
            Ok(Command::WidgetToggle { name: name.to_string(), enabled })
        }
        "widget.setImage" => {
            let v = single_arg(&args, "dataUrl")?;
            let url = v.as_str().and_then(|s| crate::sanitize::data_url(s, DATA_URL_MAX));
            match url {
                Some(u) => Ok(Command::WidgetSetImage { data_url: u }),
                None => Err(IpcError::invalid(
                    "\"dataUrl\" must be a base64 image/png, image/jpeg or image/webp data URL under 2,000,000 characters",
                )),
            }
        }
        "notify" => {
            check_keys(&args, &["title", "body", "level"], &["title", "body"])?;
            let title = text_arg(&args, "title", TITLE_MAX, false)?;
            let body = text_arg(&args, "body", BODY_MAX, true)?;
            let level = match args.get("level") {
                None => "info".to_string(),
                Some(Value::String(s)) if matches!(s.as_str(), "info" | "warn" | "error") => s.clone(),
                Some(_) => return Err(IpcError::invalid("\"level\" must be one of: info, warn, error")),
            };
            Ok(Command::Notify { title, body, level })
        }
        "launcher.query" => {
            check_keys(&args, &["query"], &["query"])?;
            Ok(Command::LauncherQuery { query: text_arg(&args, "query", QUERY_MAX, true)? })
        }
        "launcher.launch" => {
            check_keys(&args, &["id"], &["id"])?;
            Ok(Command::LauncherLaunch { id: text_arg(&args, "id", ID_TEXT_MAX, false)? })
        }
        _ => Err(IpcError::unknown_command()),
    }
}

/// Envelope for successful responses.
pub fn ok_response(data: Value) -> Value {
    serde_json::json!({ "ok": true, "data": data })
}

/// Envelope for error responses.
pub fn error_response(code: &str, message: &str) -> Value {
    serde_json::json!({ "ok": false, "error": { "code": code, "message": message } })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn whitelist_has_24_unique_commands() {
        let mut set = WHITELIST.to_vec();
        set.sort_unstable();
        set.dedup();
        assert_eq!(set.len(), 24);
        assert_eq!(WHITELIST.len(), 24);
    }

    #[test]
    fn every_whitelisted_name_parses_with_valid_args() {
        let cases: Vec<(&str, Value)> = vec![
            ("state.get", json!({})),
            ("daemon.status", json!({})),
            ("daemon.quit", json!({})),
            ("config.reload", json!({})),
            ("theme.list", json!({})),
            ("theme.set", json!({ "id": "cyber-lavender" })),
            ("locale.list", json!({})),
            ("locale.set", json!({ "code": "pt-BR" })),
            ("layout.set", json!({ "mode": "master" })),
            ("layout.cycle", json!({})),
            ("tiling.toggle", json!({})),
            ("tile.now", json!({})),
            ("window.list", json!({})),
            ("window.focus", json!({ "id": 42 })),
            ("window.close", json!({ "id": 42 })),
            ("workspace.switch", json!({ "id": 3 })),
            ("scratchpad.toggle", json!({ "slot": 1 })),
            ("widget.toggle", json!({ "name": "cava", "enabled": true })),
            ("widget.setImage", json!({ "dataUrl": "data:image/png;base64,AAAA" })),
            ("notify", json!({ "title": "Hello", "body": "World", "level": "info" })),
            ("notification.clear", json!({})),
            ("launcher.query", json!({ "query": "fire" })),
            ("launcher.launch", json!({ "id": "terminal" })),
            ("audio.levels", json!({})),
        ];
        for (name, args) in cases {
            assert!(parse_command(name, &args).is_ok(), "should accept {name}");
        }
    }

    #[test]
    fn unknown_command_is_rejected() {
        let err = parse_command("shell.exec", &json!({})).unwrap_err();
        assert_eq!(err.code, "UNKNOWN_COMMAND");
        let err = parse_command("eval", &json!({})).unwrap_err();
        assert_eq!(err.code, "UNKNOWN_COMMAND");
    }

    #[test]
    fn extra_keys_and_bad_types_are_rejected() {
        assert_eq!(parse_command("state.get", &json!({ "x": 1 })).unwrap_err().code, "INVALID_ARGS");
        assert_eq!(parse_command("theme.set", &json!({ "id": "../../etc" })).unwrap_err().code, "INVALID_ARGS");
        assert_eq!(parse_command("theme.set", &json!({ "id": 5 })).unwrap_err().code, "INVALID_ARGS");
        assert_eq!(parse_command("locale.set", &json!({ "code": "english" })).unwrap_err().code, "INVALID_ARGS");
        assert_eq!(parse_command("layout.set", &json!({ "mode": "spiral" })).unwrap_err().code, "INVALID_ARGS");
        assert_eq!(parse_command("window.focus", &json!({ "id": -1 })).unwrap_err().code, "INVALID_ARGS");
        assert_eq!(parse_command("window.focus", &json!({ "id": 1.5 })).unwrap_err().code, "INVALID_ARGS");
        assert_eq!(parse_command("window.focus", &json!({ "id": "42" })).unwrap_err().code, "INVALID_ARGS");
        assert_eq!(parse_command("widget.toggle", &json!({ "name": "rm-rf", "enabled": true })).unwrap_err().code, "INVALID_ARGS");
        assert_eq!(parse_command("widget.toggle", &json!({ "name": "cava", "enabled": "yes" })).unwrap_err().code, "INVALID_ARGS");
        assert_eq!(parse_command("notify", &json!({ "title": "a" })).unwrap_err().code, "INVALID_ARGS");
        assert_eq!(parse_command("notify", &json!({ "title": "a", "body": "b", "level": "debug" })).unwrap_err().code, "INVALID_ARGS");
        assert_eq!(parse_command("widget.setImage", &json!({ "dataUrl": "data:text/html;base64,AAAA" })).unwrap_err().code, "INVALID_ARGS");
        assert_eq!(parse_command("state.get", &json!([])).unwrap_err().code, "INVALID_ARGS");
    }

    #[test]
    fn markup_and_long_text_are_rejected() {
        let err = parse_command("notify", &json!({ "title": "<img src=x onerror=alert(1)>", "body": "x" })).unwrap_err();
        assert_eq!(err.code, "INVALID_ARGS");
        let err = parse_command("notify", &json!({ "title": "ok", "body": "<script>alert(1)</script>" })).unwrap_err();
        assert_eq!(err.code, "INVALID_ARGS");
        let long = "a".repeat(201);
        let err = parse_command("notify", &json!({ "title": long, "body": "x" })).unwrap_err();
        assert_eq!(err.code, "INVALID_ARGS");
        let err = parse_command("launcher.query", &json!({ "query": "x".repeat(101) })).unwrap_err();
        assert_eq!(err.code, "INVALID_ARGS");
        let err = parse_command("notify", &json!({ "title": "ok", "body": "bad\u{0007}bell" })).unwrap_err();
        assert_eq!(err.code, "INVALID_ARGS");
    }

    #[test]
    fn workspace_and_scratchpad_ranges() {
        assert!(parse_command("workspace.switch", &json!({ "id": 10 })).is_ok());
        assert!(parse_command("workspace.switch", &json!({ "id": 11 })).is_err());
        assert!(parse_command("scratchpad.toggle", &json!({ "slot": 9 })).is_ok());
        assert!(parse_command("scratchpad.toggle", &json!({ "slot": 10 })).is_err());
    }

    #[test]
    fn envelopes_have_expected_shape() {
        let ok = ok_response(json!({ "x": 1 }));
        assert_eq!(ok["ok"], json!(true));
        assert_eq!(ok["data"]["x"], json!(1));
        let err = error_response("NOT_FOUND", "missing");
        assert_eq!(err["ok"], json!(false));
        assert_eq!(err["error"]["code"], json!("NOT_FOUND"));
    }
}
