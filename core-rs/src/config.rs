//! Configuration model, TOML persistence, validation and clamping.

use serde::{Deserialize, Serialize};
use std::path::Path;

pub const THEME_ID_MAX: usize = 40;
pub const FLOAT_RULE_MAX: usize = 200;
pub const PROCESS_RULE_MAX: usize = 200;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Config {
    // Scalar and array-of-scalar values first: TOML requires plain values before tables.
    pub theme: String,
    pub locale: String,
    pub float_rules: Vec<String>,
    pub bar: BarConfig,
    pub gaps: GapsConfig,
    pub border: BorderConfig,
    pub tiling: TilingConfig,
    pub workspace_rules: Vec<WorkspaceRule>,
    pub scratchpads: Vec<ScratchpadRule>,
    pub hotkeys: HotkeysConfig,
    pub widgets: Widgets,
    pub widgets_config: WidgetsConfig,
    pub server: ServerConfig,
    pub notifications: NotificationsConfig,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct BarConfig {
    pub height: u32,
    pub top: u32,
    pub margin: u32,
    pub monitor: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct GapsConfig {
    pub inner: u32,
    pub outer: u32,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct BorderConfig {
    pub width: u32,
    pub active_color: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct TilingConfig {
    pub enabled: bool,
    pub mode: String,
    pub master_ratio: f32,
    pub gap: u32,
    pub poll_ms: u32,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct WorkspaceRule {
    pub process: String,
    pub workspace: u32,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct ScratchpadRule {
    pub hotkey: String,
    pub process: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct HotkeysConfig {
    pub reload: String,
    pub launcher: String,
    pub cycle_layout: String,
    pub toggle_tiling: String,
    pub workspace_prefix: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct Widgets {
    pub fastfetch: bool,
    pub clock: bool,
    pub cava: bool,
    pub btop: bool,
    pub matrix: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct WidgetsConfig {
    pub image: Option<String>,
    pub cava_sensitivity: f32,
    pub matrix_density: u32,
    pub btop_interval_ms: u32,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct ServerConfig {
    pub port: u16,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct NotificationsConfig {
    pub max: u32,
}

pub const WIDGET_NAMES: [&str; 5] = ["fastfetch", "clock", "cava", "btop", "matrix"];

impl Default for BarConfig {
    fn default() -> Self {
        Self { height: 44, top: 8, margin: 10, monitor: "primary".into() }
    }
}
impl Default for GapsConfig {
    fn default() -> Self {
        Self { inner: 8, outer: 12 }
    }
}
impl Default for BorderConfig {
    fn default() -> Self {
        Self { width: 2, active_color: "#C9A7FF".into() }
    }
}
impl Default for TilingConfig {
    fn default() -> Self {
        Self { enabled: true, mode: "dwindle".into(), master_ratio: 0.6, gap: 8, poll_ms: 150 }
    }
}
impl Default for WorkspaceRule {
    fn default() -> Self {
        Self { process: String::new(), workspace: 1 }
    }
}
impl Default for ScratchpadRule {
    fn default() -> Self {
        Self { hotkey: String::new(), process: String::new() }
    }
}
impl Default for HotkeysConfig {
    fn default() -> Self {
        Self {
            reload: "ALT+SHIFT+R".into(),
            launcher: "ALT+SPACE".into(),
            cycle_layout: "ALT+SHIFT+L".into(),
            toggle_tiling: "ALT+SHIFT+T".into(),
            workspace_prefix: "ALT+".into(),
        }
    }
}
impl Default for Widgets {
    fn default() -> Self {
        Self { fastfetch: true, clock: true, cava: true, btop: true, matrix: false }
    }
}
impl Default for WidgetsConfig {
    fn default() -> Self {
        Self { image: None, cava_sensitivity: 1.4, matrix_density: 60, btop_interval_ms: 1000 }
    }
}
impl Default for ServerConfig {
    fn default() -> Self {
        Self { port: 47820 }
    }
}
impl Default for NotificationsConfig {
    fn default() -> Self {
        Self { max: 20 }
    }
}
impl Default for Config {
    fn default() -> Self {
        Self {
            theme: "cyber-lavender".into(),
            locale: "en".into(),
            bar: BarConfig::default(),
            gaps: GapsConfig::default(),
            border: BorderConfig::default(),
            tiling: TilingConfig::default(),
            float_rules: vec![
                "Settings".into(),
                "Task Manager".into(),
                "Calculator".into(),
                "CalculatorApp".into(),
            ],
            workspace_rules: vec![WorkspaceRule { process: "explorer".into(), workspace: 1 }],
            scratchpads: vec![ScratchpadRule { hotkey: "ALT+`".into(), process: "notepad".into() }],
            hotkeys: HotkeysConfig::default(),
            widgets: Widgets::default(),
            widgets_config: WidgetsConfig::default(),
            server: ServerConfig::default(),
            notifications: NotificationsConfig::default(),
        }
    }
}

impl Config {
    /// Clamp every value into a safe range and strip dangerous content.
    pub fn normalize(&mut self) {
        let id = crate::sanitize::theme_id(&self.theme);
        self.theme = if id.is_empty() { "cyber-lavender".into() } else { id };

        let code = crate::sanitize::locale_code(&self.locale);
        self.locale = if code.is_empty() { "en".into() } else { code };

        self.bar.height = self.bar.height.clamp(24, 96);
        self.bar.top = self.bar.top.min(200);
        self.bar.margin = self.bar.margin.min(100);
        if self.bar.monitor.len() > 40 || crate::sanitize::text(&self.bar.monitor, 40).is_empty() {
            self.bar.monitor = "primary".into();
        }
        self.gaps.inner = self.gaps.inner.min(64);
        self.gaps.outer = self.gaps.outer.min(128);
        self.border.width = self.border.width.min(8);
        self.border.active_color = crate::sanitize::color(&self.border.active_color)
            .unwrap_or_else(|| "#C9A7FF".into());

        if self.tiling.mode != "dwindle" && self.tiling.mode != "master" {
            self.tiling.mode = "dwindle".into();
        }
        if !self.tiling.master_ratio.is_finite() {
            self.tiling.master_ratio = 0.6;
        }
        self.tiling.master_ratio = self.tiling.master_ratio.clamp(0.2, 0.9);
        self.tiling.gap = self.tiling.gap.min(64);
        self.tiling.poll_ms = self.tiling.poll_ms.clamp(100, 5000);

        self.float_rules.truncate(FLOAT_RULE_MAX);
        for rule in &mut self.float_rules {
            *rule = crate::sanitize::text(rule, 80);
        }
        self.float_rules.retain(|r| !r.is_empty());

        self.workspace_rules.truncate(PROCESS_RULE_MAX);
        for rule in &mut self.workspace_rules {
            rule.process = crate::sanitize::text(&rule.process, 80);
            rule.workspace = rule.workspace.clamp(1, 10);
        }
        self.workspace_rules.retain(|r| !r.process.is_empty());

        self.scratchpads.truncate(16);
        for pad in &mut self.scratchpads {
            pad.process = crate::sanitize::text(&pad.process, 80);
            pad.hotkey = crate::sanitize::text(&pad.hotkey, 40).to_uppercase();
        }
        self.scratchpads.retain(|p| !p.process.is_empty() && crate::hotkeys::parse(&p.hotkey).is_some());

        for hotkey in [
            &mut self.hotkeys.reload,
            &mut self.hotkeys.launcher,
            &mut self.hotkeys.cycle_layout,
            &mut self.hotkeys.toggle_tiling,
        ] {
            *hotkey = crate::sanitize::text(hotkey, 40).to_uppercase();
        }
        self.hotkeys.workspace_prefix = crate::sanitize::text(&self.hotkeys.workspace_prefix, 20).to_uppercase();

        self.widgets_config.image = match self.widgets_config.image.take() {
            Some(img) if crate::sanitize::data_url(&img, 2_000_000).is_some() => Some(img),
            _ => None,
        };
        if !self.widgets_config.cava_sensitivity.is_finite() {
            self.widgets_config.cava_sensitivity = 1.4;
        }
        self.widgets_config.cava_sensitivity = self.widgets_config.cava_sensitivity.clamp(0.2, 5.0);
        self.widgets_config.matrix_density = self.widgets_config.matrix_density.clamp(10, 200);
        self.widgets_config.btop_interval_ms = self.widgets_config.btop_interval_ms.clamp(250, 10_000);

        if self.server.port < 1024 {
            self.server.port = 47820;
        }
        self.notifications.max = self.notifications.max.clamp(1, 100);
    }

    pub fn widgets_map(&self) -> std::collections::BTreeMap<String, bool> {
        let mut map = std::collections::BTreeMap::new();
        map.insert("fastfetch".into(), self.widgets.fastfetch);
        map.insert("clock".into(), self.widgets.clock);
        map.insert("cava".into(), self.widgets.cava);
        map.insert("btop".into(), self.widgets.btop);
        map.insert("matrix".into(), self.widgets.matrix);
        map
    }

    pub fn set_widget(&mut self, name: &str, enabled: bool) -> bool {
        match name {
            "fastfetch" => self.widgets.fastfetch = enabled,
            "clock" => self.widgets.clock = enabled,
            "cava" => self.widgets.cava = enabled,
            "btop" => self.widgets.btop = enabled,
            "matrix" => self.widgets.matrix = enabled,
            _ => return false,
        }
        true
    }

    /// Parse TOML and normalize the result.
    pub fn from_toml(text: &str) -> Result<Config, String> {
        let mut cfg: Config = toml::from_str(text).map_err(|e| format!("Invalid configuration: {e}"))?;
        cfg.normalize();
        Ok(cfg)
    }

    pub fn to_toml(&self) -> String {
        let header = "# HyprlandCypher configuration\n# Location: %APPDATA%\\HyprlandCypher\\config.toml\n# This file is watched by the daemon and reloaded automatically.\n\n";
        let body = toml::to_string_pretty(self)
            .or_else(|_| toml::to_string_pretty(&Config::default()))
            .unwrap_or_default();
        format!("{header}{body}")
    }

    /// Load a configuration file, or create it with defaults when missing.
    pub fn load_or_init(path: &Path) -> Result<Config, String> {
        if !path.exists() {
            let cfg = Config::default();
            if let Some(parent) = path.parent() {
                let _ = std::fs::create_dir_all(parent);
            }
            std::fs::write(path, cfg.to_toml()).map_err(|e| format!("Cannot write configuration: {e}"))?;
            return Ok(cfg);
        }
        let text = std::fs::read_to_string(path).map_err(|e| format!("Cannot read configuration: {e}"))?;
        Config::from_toml(&text)
    }

    pub fn layout(&self) -> crate::types::LayoutConfig {
        crate::types::LayoutConfig {
            enabled: self.tiling.enabled,
            mode: self.tiling.mode.clone(),
            master_ratio: self.tiling.master_ratio,
            gap: self.tiling.gap,
        }
    }

    /// camelCase JSON view of the configuration (used in state snapshots and by the UI).
    pub fn to_json(&self) -> serde_json::Value {
        serde_json::json!({
            "theme": self.theme,
            "locale": self.locale,
            "bar": { "height": self.bar.height, "top": self.bar.top, "margin": self.bar.margin, "monitor": self.bar.monitor },
            "gaps": { "inner": self.gaps.inner, "outer": self.gaps.outer },
            "border": { "width": self.border.width, "activeColor": self.border.active_color },
            "tiling": {
                "enabled": self.tiling.enabled,
                "mode": self.tiling.mode,
                "masterRatio": self.tiling.master_ratio,
                "gap": self.tiling.gap,
                "pollMs": self.tiling.poll_ms
            },
            "floatRules": self.float_rules,
            "workspaceRules": self.workspace_rules.iter().map(|r| serde_json::json!({ "process": r.process, "workspace": r.workspace })).collect::<Vec<_>>(),
            "scratchpads": self.scratchpads.iter().map(|p| serde_json::json!({ "hotkey": p.hotkey, "process": p.process })).collect::<Vec<_>>(),
            "hotkeys": {
                "reload": self.hotkeys.reload,
                "launcher": self.hotkeys.launcher,
                "cycleLayout": self.hotkeys.cycle_layout,
                "toggleTiling": self.hotkeys.toggle_tiling,
                "workspacePrefix": self.hotkeys.workspace_prefix
            },
            "widgets": {
                "fastfetch": self.widgets.fastfetch,
                "clock": self.widgets.clock,
                "cava": self.widgets.cava,
                "btop": self.widgets.btop,
                "matrix": self.widgets.matrix
            },
            "widgetsConfig": {
                "image": self.widgets_config.image,
                "cavaSensitivity": self.widgets_config.cava_sensitivity,
                "matrixDensity": self.widgets_config.matrix_density,
                "btopIntervalMs": self.widgets_config.btop_interval_ms
            },
            "server": { "port": self.server.port },
            "notifications": { "max": self.notifications.max }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_roundtrip_toml() {
        let cfg = Config::default();
        let text = cfg.to_toml();
        assert!(text.contains("[tiling]"), "serialized TOML must contain tables");
        assert!(text.contains("mode = \"dwindle\""));
        let parsed = Config::from_toml(&text).unwrap();
        assert_eq!(cfg, parsed);
    }

    #[test]
    fn custom_values_roundtrip_toml() {
        let mut cfg = Config::default();
        cfg.theme = "nord".into();
        cfg.tiling.mode = "master".into();
        cfg.tiling.master_ratio = 0.7;
        cfg.gaps.inner = 16;
        cfg.float_rules = vec!["Settings".into()];
        cfg.workspace_rules = vec![WorkspaceRule { process: "code".into(), workspace: 3 }];
        cfg.widgets.matrix = true;
        cfg.server.port = 49000;
        let text = cfg.to_toml();
        assert!(text.contains("mode = \"master\""));
        let parsed = Config::from_toml(&text).unwrap();
        assert_eq!(parsed, cfg);
    }

    #[test]
    fn normalize_clamps_bad_values() {
        let mut cfg = Config::default();
        cfg.theme = "../../etc/passwd".into();
        cfg.locale = "<script>alert(1)</script>".into();
        cfg.gaps.inner = 9999;
        cfg.tiling.mode = "spiral".into();
        cfg.tiling.master_ratio = 42.0;
        cfg.server.port = 80;
        cfg.border.active_color = "url(javascript:alert(1))".into();
        cfg.widgets_config.image = Some("javascript:alert(1)".into());
        cfg.normalize();
        assert_eq!(cfg.theme, "cyber-lavender");
        assert_eq!(cfg.locale, "en");
        assert_eq!(cfg.gaps.inner, 64);
        assert_eq!(cfg.tiling.mode, "dwindle");
        assert_eq!(cfg.tiling.master_ratio, 0.9);
        assert_eq!(cfg.server.port, 47820);
        assert_eq!(cfg.border.active_color, "#C9A7FF");
        assert!(cfg.widgets_config.image.is_none());
    }

    #[test]
    fn widgets_can_be_toggled_by_name() {
        let mut cfg = Config::default();
        assert!(cfg.set_widget("matrix", true));
        assert!(cfg.widgets.matrix);
        assert!(!cfg.set_widget("unknown", true));
        assert_eq!(cfg.widgets_map().len(), 5);
    }
}
