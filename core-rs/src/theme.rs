//! Theme loading and validation. Colors are always re-sanitized before use.

use crate::types::{Theme, ThemeColors, ThemeGaps, ThemeGlass, ThemeRadius};
use serde_json::Value;
use std::path::Path;

pub const EMBEDDED_DEFAULT_THEME: &str = include_str!("../../themes/cyber-lavender.json");
pub const ACCENT_FALLBACK: &str = "#C9A7FF";

fn fallback_colors() -> ThemeColors {
    ThemeColors {
        bg: "#0B0A12".into(),
        bg_alt: "#12101C".into(),
        surface: "#181527".into(),
        surface_alt: "#221D38".into(),
        text: "#EDE9FF".into(),
        text_muted: "#A9A1C9".into(),
        accent: ACCENT_FALLBACK.into(),
        accent_alt: "#8B6BFF".into(),
        border: "#3B335C".into(),
        border_active: ACCENT_FALLBACK.into(),
        danger: "#FF6B8B".into(),
        warning: "#FFC66D".into(),
        success: "#7DE2A8".into(),
        info: "#7CC7FF".into(),
    }
}

fn builtin_theme() -> Theme {
    Theme {
        id: "cyber-lavender".into(),
        name: "Cyber Lavender".into(),
        author: "CypherDev121".into(),
        mode: "dark".into(),
        colors: fallback_colors(),
        glass: ThemeGlass { blur: 22.0, opacity: 0.62, saturate: 1.5 },
        radius: ThemeRadius { pill: 999.0, window: 18.0 },
        border_width: 1.0,
        gaps: ThemeGaps { inner: 8, outer: 12 },
    }
}

pub fn default_theme() -> Theme {
    match serde_json::from_str::<Value>(EMBEDDED_DEFAULT_THEME) {
        Ok(value) => validate_theme(&value).unwrap_or_else(|_| builtin_theme()),
        Err(_) => builtin_theme(),
    }
}

fn num(v: &Value, key: &str, default: f32, min: f32, max: f32) -> f32 {
    match v.get(key).and_then(Value::as_f64) {
        Some(n) if n.is_finite() => (n as f32).clamp(min, max),
        _ => default,
    }
}

fn color_or(v: &Value, key: &str, default: &str) -> String {
    v.get(key)
        .and_then(Value::as_str)
        .and_then(crate::sanitize::color)
        .unwrap_or_else(|| default.to_string())
}

/// Validate untrusted theme JSON; invalid colors fall back to safe defaults.
pub fn validate_theme(raw: &Value) -> Result<Theme, String> {
    if !raw.is_object() {
        return Err("Theme must be a JSON object".into());
    }
    let id = raw.get("id").and_then(Value::as_str).map(crate::sanitize::theme_id).unwrap_or_default();
    if id.is_empty() {
        return Err("Theme id is missing or invalid".into());
    }
    let name = raw
        .get("name")
        .and_then(Value::as_str)
        .map(|s| crate::sanitize::text(s, 60))
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "Unnamed".into());
    let author = raw
        .get("author")
        .and_then(Value::as_str)
        .map(|s| crate::sanitize::text(s, 60))
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "Unknown".into());
    let mode = match raw.get("mode").and_then(Value::as_str) {
        Some("light") => "light",
        _ => "dark",
    }
    .to_string();

    let def = fallback_colors();
    let c = raw.get("colors").cloned().unwrap_or(Value::Null);
    let colors = ThemeColors {
        bg: color_or(&c, "bg", &def.bg),
        bg_alt: color_or(&c, "bgAlt", &def.bg_alt),
        surface: color_or(&c, "surface", &def.surface),
        surface_alt: color_or(&c, "surfaceAlt", &def.surface_alt),
        text: color_or(&c, "text", &def.text),
        text_muted: color_or(&c, "textMuted", &def.text_muted),
        accent: color_or(&c, "accent", &def.accent),
        accent_alt: color_or(&c, "accentAlt", &def.accent_alt),
        border: color_or(&c, "border", &def.border),
        border_active: color_or(&c, "borderActive", &def.border_active),
        danger: color_or(&c, "danger", &def.danger),
        warning: color_or(&c, "warning", &def.warning),
        success: color_or(&c, "success", &def.success),
        info: color_or(&c, "info", &def.info),
    };

    let g = raw.get("glass").cloned().unwrap_or(Value::Null);
    let glass = ThemeGlass {
        blur: num(&g, "blur", 22.0, 0.0, 64.0),
        opacity: num(&g, "opacity", 0.62, 0.0, 1.0),
        saturate: num(&g, "saturate", 1.5, 0.0, 4.0),
    };
    let r = raw.get("radius").cloned().unwrap_or(Value::Null);
    let radius = ThemeRadius {
        pill: num(&r, "pill", 999.0, 0.0, 999.0),
        window: num(&r, "window", 18.0, 0.0, 64.0),
    };
    let gaps_raw = raw.get("gaps").cloned().unwrap_or(Value::Null);
    let gaps = ThemeGaps {
        inner: num(&gaps_raw, "inner", 8.0, 0.0, 64.0) as u32,
        outer: num(&gaps_raw, "outer", 12.0, 0.0, 128.0) as u32,
    };
    let border_width = num(raw, "borderWidth", 1.0, 0.0, 8.0);

    Ok(Theme { id, name, author, mode, colors, glass, radius, border_width, gaps })
}

/// Load every `*.json` theme in `dir`, sorted by id. Falls back to the embedded default.
pub fn load_themes(dir: Option<&Path>) -> Vec<Theme> {
    let mut themes: Vec<Theme> = Vec::new();
    if let Some(dir) = dir {
        if let Ok(entries) = std::fs::read_dir(dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.extension().and_then(|e| e.to_str()) != Some("json") {
                    continue;
                }
                if path.file_name().and_then(|n| n.to_str()) == Some("manifest.json") {
                    continue;
                }
                if let Ok(text) = std::fs::read_to_string(&path) {
                    if let Ok(value) = serde_json::from_str::<Value>(&text) {
                        if let Ok(theme) = validate_theme(&value) {
                            themes.push(theme);
                        }
                    }
                }
            }
        }
    }
    themes.sort_by(|a, b| a.id.cmp(&b.id));
    themes.dedup_by(|a, b| a.id == b.id);
    if themes.is_empty() {
        themes.push(default_theme());
    }
    themes
}

pub fn find_theme(themes: &[Theme], id: &str) -> Option<Theme> {
    themes.iter().find(|t| t.id == id).cloned()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn embedded_default_theme_is_valid() {
        let t = default_theme();
        assert_eq!(t.id, "cyber-lavender");
        assert_eq!(t.colors.accent, "#C9A7FF");
        assert!(t.glass.blur > 0.0);
    }

    #[test]
    fn invalid_colors_fall_back() {
        let raw = json!({
            "id": "evil-theme",
            "name": "Evil <script>",
            "author": "x",
            "mode": "light",
            "colors": { "bg": "url(javascript:alert(1))", "accent": "#112233", "text": "red;}" },
            "glass": { "blur": 999, "opacity": 5, "saturate": -3 }
        });
        let t = validate_theme(&raw).unwrap();
        assert_eq!(t.id, "evil-theme");
        assert_eq!(t.name, "Evil <script>"); // sanitized at render time by the UI / text escaping
        assert_eq!(t.mode, "light");
        assert_eq!(t.colors.accent, "#112233");
        assert!(t.colors.bg.starts_with('#'));
        assert!(t.colors.text.starts_with('#'));
        assert_eq!(t.glass.blur, 64.0);
        assert_eq!(t.glass.opacity, 1.0);
        assert_eq!(t.glass.saturate, 0.0);
    }

    #[test]
    fn missing_id_is_rejected() {
        assert!(validate_theme(&json!({ "name": "x" })).is_err());
        assert!(validate_theme(&json!("string")).is_err());
        assert!(validate_theme(&json!({ "id": "../.." })).is_err());
    }
}
