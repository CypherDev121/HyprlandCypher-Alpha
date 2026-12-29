//! HyprlandCypher executable: daemon (`HyprlandCypher.exe`) and companion CLI.

use clap::{Parser, Subcommand};
use hyprlandcypher::client;
use hyprlandcypher::config::Config;
use hyprlandcypher::paths;
use hyprlandcypher::state::{spawn_background_threads, AppState};
use hyprlandcypher::types::VERSION;
use serde_json::{json, Value};
use std::path::PathBuf;
use std::process::ExitCode;

#[derive(Parser, Debug)]
#[command(
    name = "HyprlandCypher",
    version = VERSION,
    about = "Hyprland-style desktop environment for Windows (daemon and CLI)",
    long_about = "HyprlandCypher runs a low-overhead daemon that tiles windows (dwindle/master), serves the glassmorphism UI on 127.0.0.1 and answers CLI commands over a strictly validated loopback API."
)]
struct Cli {
    /// Override the daemon TCP port (default: config value, usually 47820)
    #[arg(long, global = true)]
    port: Option<u16>,
    /// Path to config.toml (default: %APPDATA%\HyprlandCypher\config.toml)
    #[arg(long, global = true)]
    config: Option<String>,
    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand, Debug)]
enum Commands {
    /// Start the HyprlandCypher daemon (default when no command is given)
    Daemon,
    /// Show daemon version, PID, port and uptime
    Status,
    /// Stop the running daemon and make sure the default desktop is running
    Stop,
    /// Reload config.toml, themes and locales (hot reload)
    Reload,
    /// Open the UI in an Edge/Chrome app window
    Open,
    /// List or select themes
    Theme {
        #[command(subcommand)]
        action: ThemeAction,
    },
    /// List or select the UI language (70+ locales)
    Locale {
        #[command(subcommand)]
        action: LocaleAction,
    },
    /// Change the tiling layout
    Layout {
        #[command(subcommand)]
        action: LayoutAction,
    },
    /// List widgets or toggle one on/off
    Widget {
        #[command(subcommand)]
        action: WidgetAction,
    },
    /// Send a desktop notification to the notification center
    Notify {
        /// Notification title
        title: String,
        /// Notification body
        body: String,
        /// Level: info, warn or error
        #[arg(long, default_value = "info")]
        level: String,
    },
    /// Tile windows once, right now
    Tile,
    /// List managed top-level windows
    Windows,
    /// Switch to a workspace (1-10)
    Workspace {
        /// Workspace number
        id: u32,
    },
    /// Show or create the configuration file
    Config {
        #[command(subcommand)]
        action: ConfigAction,
    },
}

#[derive(Subcommand, Debug)]
enum ThemeAction {
    /// List available themes
    List,
    /// Apply a theme by id (for example cyber-lavender or obsidian-dark)
    Set { id: String },
}

#[derive(Subcommand, Debug)]
enum LocaleAction {
    /// List available locales
    List,
    /// Apply a locale by code (for example en, fr, pt-BR, ja)
    Set { code: String },
}

#[derive(Subcommand, Debug)]
enum LayoutAction {
    /// Set the layout mode: dwindle or master
    Set { mode: String },
}

#[derive(Subcommand, Debug)]
enum WidgetAction {
    /// List widgets and their state
    List,
    /// Enable or disable a widget: fastfetch, clock, cava, btop, matrix
    Toggle {
        name: String,
        /// on or off
        state: String,
    },
}

#[derive(Subcommand, Debug)]
enum ConfigAction {
    /// Print the configuration file path
    Path,
    /// Create the configuration file with defaults if it does not exist
    Init,
}

fn resolve_port(cli_port: Option<u16>, cli_config: Option<&str>) -> u16 {
    if let Some(port) = cli_port {
        return port;
    }
    if let Ok(port) = std::env::var("HYPRLANDCYPHER_PORT") {
        if let Ok(port) = port.parse::<u16>() {
            if port >= 1024 {
                return port;
            }
        }
    }
    let path = paths::config_path(cli_config);
    if let Ok(text) = std::fs::read_to_string(&path) {
        if let Ok(cfg) = Config::from_toml(&text) {
            return cfg.server.port;
        }
    }
    47820
}

fn print_data(data: &Value) {
    println!("{}", serde_json::to_string_pretty(data).unwrap_or_else(|_| data.to_string()));
}

fn run(cli: Cli) -> ExitCode {
    let cli_port = cli.port;
    let cli_config = cli.config.clone();
    let config_path = paths::config_path(cli_config.as_deref());
    let command = cli.command.unwrap_or(Commands::Daemon);
    match command {
        Commands::Daemon => {
            let state = AppState::new(config_path, cli_port);
            spawn_background_threads(std::sync::Arc::clone(&state));
            if let Err(err) = hyprlandcypher::server::serve(state) {
                eprintln!("Error: {err}");
                return ExitCode::from(1);
            }
            ExitCode::SUCCESS
        }
        Commands::Config { action } => {
            match action {
                ConfigAction::Path => println!("{}", config_path.display()),
                ConfigAction::Init => match Config::load_or_init(&config_path) {
                    Ok(_) => println!("Configuration ready at {}", config_path.display()),
                    Err(err) => {
                        eprintln!("Error: {err}");
                        return ExitCode::from(1);
                    }
                },
            }
            ExitCode::SUCCESS
        }
        other => {
            let port = resolve_port(cli_port, cli_config.as_deref());
            let result: Result<Option<String>, String> = match other {
                Commands::Status => client::call_command(port, "daemon.status", json!({})).map(|d| {
                    Some(format!(
                        "HyprlandCypher v{} is running (pid {}, port {}, uptime {}s)",
                        d["version"].as_str().unwrap_or("?"),
                        d["pid"].as_u64().unwrap_or(0),
                        d["port"].as_u64().unwrap_or(port as u64),
                        d["uptimeSecs"].as_u64().unwrap_or(0)
                    ))
                }),
                Commands::Stop => client::call_command(port, "daemon.quit", json!({})).map(|_| Some("Daemon stopped. Default Windows desktop is available.".into())),
                Commands::Reload => client::call_command(port, "config.reload", json!({})).map(|_| Some("Configuration reloaded.".into())),
                Commands::Open => {
                    if let Err(err) = client::api_command(port, "daemon.status", json!({})) {
                        Err(err)
                    } else {
                        client::open_ui(port).map(|_| Some(format!("Opened HyprlandCypher UI at http://127.0.0.1:{port}/")))
                    }
                }
                Commands::Theme { action } => match action {
                    ThemeAction::List => client::call_command(port, "theme.list", json!({})).map(|d| {
                        let mut out = String::new();
                        if let Some(themes) = d["themes"].as_array() {
                            for theme in themes {
                                out.push_str(&format!(
                                    "{} - {} ({})\n",
                                    theme["id"].as_str().unwrap_or(""),
                                    theme["name"].as_str().unwrap_or(""),
                                    theme["mode"].as_str().unwrap_or("dark")
                                ));
                            }
                        }
                        Some(out.trim_end().to_string())
                    }),
                    ThemeAction::Set { id } => client::call_command(port, "theme.set", json!({ "id": id })).map(|d| {
                        Some(format!("Theme set to {}.", d["theme"]["id"].as_str().unwrap_or(&id)))
                    }),
                },
                Commands::Locale { action } => match action {
                    LocaleAction::List => client::call_command(port, "locale.list", json!({})).map(|d| {
                        let mut out = String::new();
                        if let Some(locales) = d["locales"].as_array() {
                            for l in locales {
                                out.push_str(&format!(
                                    "{} - {} ({})\n",
                                    l["code"].as_str().unwrap_or(""),
                                    l["name"].as_str().unwrap_or(""),
                                    l["nativeName"].as_str().unwrap_or("")
                                ));
                            }
                        }
                        Some(out.trim_end().to_string())
                    }),
                    LocaleAction::Set { code } => client::call_command(port, "locale.set", json!({ "code": code })).map(|d| {
                        Some(format!("Locale set to {}.", d["locale"].as_str().unwrap_or(&code)))
                    }),
                },
                Commands::Layout { action } => match action {
                    LayoutAction::Set { mode } => client::call_command(port, "layout.set", json!({ "mode": mode })).map(|d| {
                        Some(format!("Layout set to {}.", d["layout"]["mode"].as_str().unwrap_or(&mode)))
                    }),
                },
                Commands::Widget { action } => match action {
                    WidgetAction::List => client::call_command(port, "state.get", json!({})).map(|d| {
                        let mut out = String::new();
                        if let Some(map) = d["widgets"].as_object() {
                            for (name, enabled) in map {
                                out.push_str(&format!("{}: {}\n", name, if enabled.as_bool() == Some(true) { "on" } else { "off" }));
                            }
                        }
                        Some(out.trim_end().to_string())
                    }),
                    WidgetAction::Toggle { name, state } => {
                        let enabled = match state.to_ascii_lowercase().as_str() {
                            "on" | "true" | "1" | "enable" | "enabled" => Ok(true),
                            "off" | "false" | "0" | "disable" | "disabled" => Ok(false),
                            _ => Err("State must be \"on\" or \"off\"".to_string()),
                        };
                        match enabled {
                            Ok(enabled) => client::call_command(port, "widget.toggle", json!({ "name": name, "enabled": enabled })).map(|_| {
                                Some(format!("Widget {name} {}.", if enabled { "enabled" } else { "disabled" }))
                            }),
                            Err(err) => Err(err),
                        }
                    }
                },
                Commands::Notify { title, body, level } => client::call_command(port, "notify", json!({ "title": title, "body": body, "level": level }))
                    .map(|_| Some("Notification sent.".into())),
                Commands::Tile => client::call_command(port, "tile.now", json!({})).map(|d| {
                    Some(format!("Tiled {} windows.", d["tiled"].as_u64().unwrap_or(0)))
                }),
                Commands::Windows => client::call_command(port, "window.list", json!({})).map(|d| {
                    let mut out = String::from("id\tworkspace\tfloating\tprocess\ttitle\n");
                    if let Some(windows) = d["windows"].as_array() {
                        for w in windows {
                            out.push_str(&format!(
                                "{}\t{}\t{}\t{}\t{}\n",
                                w["id"],
                                w["workspace"],
                                if w["floating"].as_bool() == Some(true) { "yes" } else { "no" },
                                w["process"].as_str().unwrap_or(""),
                                w["title"].as_str().unwrap_or("")
                            ));
                        }
                    }
                    Some(out.trim_end().to_string())
                }),
                Commands::Workspace { id } => client::call_command(port, "workspace.switch", json!({ "id": id }))
                    .map(|_| Some(format!("Switched to workspace {id}."))),
                Commands::Daemon | Commands::Config { .. } => Ok(None),
            };
            match result {
                Ok(Some(message)) => {
                    if !message.is_empty() {
                        println!("{message}");
                    }
                    ExitCode::SUCCESS
                }
                Ok(None) => ExitCode::SUCCESS,
                Err(err) => {
                    eprintln!("Error: {err}");
                    ExitCode::from(1)
                }
            }
        }
    }
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    run(cli)
}

// Keep `print_data` and `PathBuf` available for future JSON output modes.
#[allow(dead_code)]
fn _debug_dump(value: &Value) {
    let _ = PathBuf::new();
    print_data(value);
}
