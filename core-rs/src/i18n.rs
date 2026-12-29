//! Locale loading for the 70+ language packs in `locales/`.

use crate::types::LocaleMeta;
use serde_json::Value;
use std::collections::BTreeMap;
use std::path::Path;

pub const EMBEDDED_EN: &str = include_str!("../../locales/en.json");
pub const MAX_STRING_LEN: usize = 500;
pub const MAX_KEYS: usize = 500;

#[derive(Clone, Debug)]
pub struct LocaleFile {
    pub meta: LocaleMeta,
    pub strings: BTreeMap<String, String>,
}

fn parse_locale(text: &str) -> Result<LocaleFile, String> {
    let raw: Value = serde_json::from_str(text).map_err(|e| format!("Invalid JSON: {e}"))?;
    parse_locale_value(&raw)
}

fn parse_locale_value(raw: &Value) -> Result<LocaleFile, String> {
    let meta = raw.get("meta").ok_or("Missing meta")?;
    let code = meta
        .get("code")
        .and_then(Value::as_str)
        .map(crate::sanitize::locale_code)
        .ok_or("Invalid meta.code")?;
    if crate::sanitize::locale_code(code.as_str()).is_empty() {
        return Err("Invalid meta.code".into());
    }
    let name = meta.get("name").and_then(Value::as_str).map(|s| crate::sanitize::text(s, 60)).unwrap_or_default();
    let native_name = meta
        .get("nativeName")
        .and_then(Value::as_str)
        .map(|s| crate::sanitize::text(s, 60))
        .unwrap_or_default();
    let rtl = meta.get("rtl").and_then(Value::as_bool).unwrap_or(false);
    if code.is_empty() || name.is_empty() || native_name.is_empty() {
        return Err("Incomplete meta".into());
    }
    let strings_raw = raw.get("strings").and_then(Value::as_object).ok_or("Missing strings")?;
    if strings_raw.len() > MAX_KEYS {
        return Err("Too many strings".into());
    }
    let mut strings = BTreeMap::new();
    for (key, value) in strings_raw {
        if key.len() > 80 || key.chars().any(|c| c.is_control()) {
            continue;
        }
        let Some(text) = value.as_str() else { continue };
        let text = text.trim();
        if text.is_empty() || text.chars().count() > MAX_STRING_LEN || text.contains('<') || text.contains('>') {
            continue;
        }
        strings.insert(key.clone(), text.to_string());
    }
    Ok(LocaleFile { meta: LocaleMeta { code, name, native_name, rtl }, strings })
}

/// Built-in English fallback, always available even without files on disk.
pub fn english() -> LocaleFile {
    parse_locale(EMBEDDED_EN).expect("embedded en.json is valid")
}

/// Load every locale file from `dir`; English is always present.
pub fn load_locales(dir: Option<&Path>) -> BTreeMap<String, LocaleFile> {
    let mut map: BTreeMap<String, LocaleFile> = BTreeMap::new();
    if let Some(dir) = dir {
        if let Ok(entries) = std::fs::read_dir(dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.extension().and_then(|e| e.to_str()) != Some("json") {
                    continue;
                }
                if let Ok(text) = std::fs::read_to_string(&path) {
                    if let Ok(file) = parse_locale(&text) {
                        map.insert(file.meta.code.clone(), file);
                    }
                }
            }
        }
    }
    map.entry("en".to_string()).or_insert_with(english);
    map
}

/// Metadata list sorted by English name for the settings panel.
pub fn locale_metas(locales: &BTreeMap<String, LocaleFile>) -> Vec<LocaleMeta> {
    let mut metas: Vec<LocaleMeta> = locales.values().map(|l| l.meta.clone()).collect();
    metas.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    metas
}

/// Strings for `code`, with English fallback for missing keys.
pub fn strings_for(locales: &BTreeMap<String, LocaleFile>, code: &str) -> (String, BTreeMap<String, String>) {
    let en = english();
    let (actual_code, file) = match locales.get(code) {
        Some(f) => (f.meta.code.clone(), f),
        None => ("en".to_string(), &en),
    };
    let mut out = en.strings.clone();
    for (k, v) in &file.strings {
        out.insert(k.clone(), v.clone());
    }
    (actual_code, out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn embedded_english_loads() {
        let en = english();
        assert_eq!(en.meta.code, "en");
        assert_eq!(en.strings.get("app.name").map(String::as_str), Some("HyprlandCypher"));
        assert!(en.strings.len() >= 30);
    }

    #[test]
    fn fallback_to_english_for_unknown_locale() {
        let locales = load_locales(None);
        let (code, strings) = strings_for(&locales, "xx-YY");
        assert_eq!(code, "en");
        assert_eq!(strings["common.close"], "Close");
    }

    #[test]
    fn strips_markup_strings() {
        let raw = serde_json::json!({
            "meta": { "code": "fr", "name": "French", "nativeName": "Français", "rtl": false },
            "strings": { "a": "bonjour", "b": "<script>x</script>", "c": "  " }
        });
        let file = parse_locale_value(&raw).unwrap();
        assert!(file.strings.contains_key("a"));
        assert!(!file.strings.contains_key("b"));
        assert!(!file.strings.contains_key("c"));
    }

    #[test]
    fn repo_locales_folder_has_70_plus_languages() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("locales");
        let locales = load_locales(Some(&dir));
        assert!(locales.len() >= 70, "expected 70+ locales, got {}", locales.len());
        let en = english();
        for (code, file) in &locales {
            for key in en.strings.keys() {
                assert!(file.strings.contains_key(key), "locale {code} is missing key {key}");
            }
        }
    }
}
