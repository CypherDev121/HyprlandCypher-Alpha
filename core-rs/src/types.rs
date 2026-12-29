//! Wire types shared with the TypeScript frontend (see docs/IPC-PROTOCOL.md).
//! JSON field names are camelCase to match `shared-ts/src/types.ts`.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "camelCase")]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

impl Rect {
    pub fn new(x: i32, y: i32, w: i32, h: i32) -> Self {
        Self { x, y, w: w.max(0), h: h.max(0) }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ThemeColors {
    pub bg: String,
    pub bg_alt: String,
    pub surface: String,
    pub surface_alt: String,
    pub text: String,
    pub text_muted: String,
    pub accent: String,
    pub accent_alt: String,
    pub border: String,
    pub border_active: String,
    pub danger: String,
    pub warning: String,
    pub success: String,
    pub info: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ThemeGlass {
    pub blur: f32,
    pub opacity: f32,
    pub saturate: f32,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ThemeRadius {
    pub pill: f32,
    pub window: f32,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ThemeGaps {
    pub inner: u32,
    pub outer: u32,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Theme {
    pub id: String,
    pub name: String,
    pub author: String,
    pub mode: String,
    pub colors: ThemeColors,
    pub glass: ThemeGlass,
    pub radius: ThemeRadius,
    pub border_width: f32,
    pub gaps: ThemeGaps,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct LocaleMeta {
    pub code: String,
    pub name: String,
    pub native_name: String,
    pub rtl: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "camelCase")]
pub struct WindowInfo {
    pub id: i64,
    pub title: String,
    pub process: String,
    pub workspace: u32,
    pub floating: bool,
    pub focused: bool,
    pub rect: Rect,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "camelCase")]
pub struct WorkspaceInfo {
    pub id: u32,
    pub name: String,
    pub active: bool,
    pub windows: u32,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct RamMetrics {
    pub used_mb: u64,
    pub total_mb: u64,
    pub percent: f32,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct BatteryMetrics {
    pub percent: u8,
    pub charging: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct NetMetrics {
    pub rx_kbps: f32,
    pub tx_kbps: f32,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Metrics {
    pub cpu: f32,
    pub ram: RamMetrics,
    pub gpu: Option<f32>,
    pub temp_c: Option<f32>,
    pub battery: Option<BatteryMetrics>,
    pub net: NetMetrics,
    pub audio_bands: Vec<f32>,
    pub timestamp: i64,
}

impl Default for Metrics {
    fn default() -> Self {
        Self {
            cpu: 0.0,
            ram: RamMetrics { used_mb: 0, total_mb: 0, percent: 0.0 },
            gpu: None,
            temp_c: None,
            battery: None,
            net: NetMetrics { rx_kbps: 0.0, tx_kbps: 0.0 },
            audio_bands: Vec::new(),
            timestamp: 0,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct NotificationItem {
    pub id: String,
    pub title: String,
    pub body: String,
    pub level: String,
    pub time: i64,
    pub read: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct LauncherEntry {
    pub id: String,
    pub name: String,
    pub exec: String,
    pub icon: String,
    pub category: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct LayoutConfig {
    pub enabled: bool,
    pub mode: String,
    pub master_ratio: f32,
    pub gap: u32,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct StateSnapshot {
    pub version: String,
    pub theme: Theme,
    pub themes: Vec<Theme>,
    pub locale: String,
    pub locales: Vec<LocaleMeta>,
    pub strings: BTreeMap<String, String>,
    /// camelCase JSON view of the configuration (see `Config::to_json`).
    pub config: serde_json::Value,
    pub widgets: BTreeMap<String, bool>,
    pub layout: LayoutConfig,
    pub workspaces: Vec<WorkspaceInfo>,
    pub active_workspace: u32,
    pub windows: Vec<WindowInfo>,
    pub metrics: Metrics,
    pub notifications: Vec<NotificationItem>,
    pub launcher: Vec<LauncherEntry>,
    pub image: Option<String>,
    pub uptime_secs: u64,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rect_is_non_negative() {
        let r = Rect::new(10, 20, -5, -8);
        assert_eq!((r.w, r.h), (0, 0));
    }

    #[test]
    fn snapshot_serializes_camel_case() {
        let theme = crate::theme::default_theme();
        let cfg = crate::config::Config::default();
        let snap = StateSnapshot {
            version: VERSION.to_string(),
            theme: theme.clone(),
            themes: vec![theme.clone()],
            locale: "en".into(),
            locales: Vec::new(),
            strings: BTreeMap::new(),
            config: cfg.to_json(),
            widgets: BTreeMap::new(),
            layout: LayoutConfig { enabled: true, mode: "dwindle".into(), master_ratio: 0.6, gap: 8 },
            workspaces: Vec::new(),
            active_workspace: 1,
            windows: Vec::new(),
            metrics: Metrics::default(),
            notifications: Vec::new(),
            launcher: Vec::new(),
            image: None,
            uptime_secs: 0,
        };
        let json = serde_json::to_value(&snap).unwrap();
        assert!(json.get("activeWorkspace").is_some());
        assert!(json["theme"]["colors"].get("accentAlt").is_some());
        assert!(json["config"]["tiling"].get("masterRatio").is_some());
        assert!(json.get("uptimeSecs").is_some());
    }
}
