//! Runtime path resolution (config, locales, themes, UI assets).

use std::path::PathBuf;

/// User configuration folder: `%APPDATA%\HyprlandCypher` on Windows.
pub fn config_dir() -> PathBuf {
    if let Ok(dir) = std::env::var("HYPRLANDCYPHER_CONFIG_DIR") {
        if !dir.trim().is_empty() {
            return PathBuf::from(dir);
        }
    }
    dirs::config_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("HyprlandCypher")
}

/// Default config file path, overridable with `HYPRLANDCYPHER_CONFIG`.
pub fn config_path(explicit: Option<&str>) -> PathBuf {
    if let Some(path) = explicit {
        if !path.trim().is_empty() {
            return PathBuf::from(path);
        }
    }
    if let Ok(path) = std::env::var("HYPRLANDCYPHER_CONFIG") {
        if !path.trim().is_empty() {
            return PathBuf::from(path);
        }
    }
    config_dir().join("config.toml")
}

/// Default port, overridable with `HYPRLANDCYPHER_PORT`.
pub fn default_port() -> u16 {
    std::env::var("HYPRLANDCYPHER_PORT")
        .ok()
        .and_then(|v| v.parse::<u16>().ok())
        .filter(|p| *p >= 1024)
        .unwrap_or(47820)
}

pub fn exe_dir() -> Option<PathBuf> {
    std::env::current_exe().ok().and_then(|p| p.parent().map(PathBuf::from))
}

fn candidates(sub: &str) -> Vec<PathBuf> {
    let mut out = Vec::new();
    if let Some(dir) = exe_dir() {
        out.push(dir.join(sub));
        out.push(dir.join("..").join(sub));
        out.push(dir.join("..").join("share").join("HyprlandCypher").join(sub));
        out.push(dir.join("..").join("..").join(sub));
    }
    if let Ok(cwd) = std::env::current_dir() {
        out.push(cwd.join(sub));
        out.push(cwd.join("..").join(sub));
    }
    out
}

fn find_dir(env_var: &str, sub: &str) -> Option<PathBuf> {
    if let Ok(dir) = std::env::var(env_var) {
        let p = PathBuf::from(dir);
        if p.is_dir() {
            return Some(p);
        }
    }
    candidates(sub).into_iter().find(|p| p.is_dir())
}

pub fn locales_dir() -> Option<PathBuf> {
    find_dir("HYPRLANDCYPHER_LOCALES_DIR", "locales")
}

pub fn themes_dir() -> Option<PathBuf> {
    find_dir("HYPRLANDCYPHER_THEMES_DIR", "themes")
}

pub fn ui_dir() -> Option<PathBuf> {
    for var in ["HYPRLANDCYPHER_UI_DIR"] {
        if let Ok(dir) = std::env::var(var) {
            let p = PathBuf::from(dir);
            if p.join("index.html").is_file() {
                return Some(p);
            }
        }
    }
    candidates("ui")
        .into_iter()
        .chain(candidates("ui-svelte/dist"))
        .find(|p| p.join("index.html").is_file())
}

pub fn runtime_file(name: &str) -> PathBuf {
    config_dir().join(name)
}
