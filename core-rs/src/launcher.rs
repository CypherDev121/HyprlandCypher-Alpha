//! Application launcher index: scans Start Menu shortcuts and adds a few built-in entries.

use crate::types::LauncherEntry;
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};

const MAX_ENTRIES: usize = 300;
const MAX_DEPTH: usize = 4;

fn stable_id(input: &str) -> String {
    let mut h = DefaultHasher::new();
    input.hash(&mut h);
    format!("a{:016x}", h.finish())
}

fn builtin_entries() -> Vec<LauncherEntry> {
    let mut out = Vec::new();
    let mut push = |id: &str, name: &str, exec: &str, icon: &str, category: &str| {
        out.push(LauncherEntry {
            id: id.to_string(),
            name: name.to_string(),
            exec: exec.to_string(),
            icon: icon.to_string(),
            category: category.to_string(),
        });
    };
    let windir = std::env::var("WINDIR").unwrap_or_else(|_| "C:\\Windows".to_string());
    let wt = PathBuf::from(&windir).join("System32").join("wt.exe");
    if wt.is_file() {
        push("builtin:terminal", "Terminal", &wt.to_string_lossy(), "terminal", "System");
    } else {
        push("builtin:terminal", "Terminal", "cmd.exe", "terminal", "System");
    }
    let explorer = PathBuf::from(&windir).join("explorer.exe");
    push("builtin:files", "File Explorer", &explorer.to_string_lossy(), "folder", "System");
    let notepad = PathBuf::from(&windir).join("System32").join("notepad.exe");
    push("builtin:notepad", "Notepad", &notepad.to_string_lossy(), "edit", "Accessories");
    let calc = PathBuf::from(&windir).join("System32").join("calc.exe");
    push("builtin:calculator", "Calculator", &calc.to_string_lossy(), "calculator", "Accessories");
    let browser = PathBuf::from("C:\\Program Files (x86)\\Microsoft\\Edge\\Application\\msedge.exe");
    if browser.is_file() {
        push("builtin:browser", "Web Browser", &browser.to_string_lossy(), "globe", "Internet");
    }
    push("builtin:settings", "Windows Settings", "ms-settings:", "settings", "System");
    push("builtin:hyprlandcypher", "HyprlandCypher Settings", "hyprlandcypher:settings", "sparkles", "HyprlandCypher");
    out
}

fn scan_dir(dir: &Path, depth: usize, out: &mut Vec<LauncherEntry>) {
    if depth > MAX_DEPTH || out.len() >= MAX_ENTRIES {
        return;
    }
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    for entry in entries.flatten() {
        if out.len() >= MAX_ENTRIES {
            return;
        }
        let path = entry.path();
        if path.is_dir() {
            scan_dir(&path, depth + 1, out);
            continue;
        }
        let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
        if !matches!(ext.as_str(), "lnk" | "url" | "exe" | "bat" | "cmd") {
            continue;
        }
        let Some(stem) = path.file_stem().and_then(|s| s.to_str()) else { continue };
        let name = crate::sanitize::text(stem, 80);
        if name.is_empty() || name.starts_with("Uninstall") {
            continue;
        }
        let exec = path.to_string_lossy().to_string();
        out.push(LauncherEntry {
            id: stable_id(&exec),
            name,
            exec,
            icon: "app".into(),
            category: "Start Menu".into(),
        });
    }
}

fn start_menu_dirs() -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    if let Ok(appdata) = std::env::var("APPDATA") {
        dirs.push(PathBuf::from(appdata).join("Microsoft\\Windows\\Start Menu\\Programs"));
    }
    if let Ok(programdata) = std::env::var("ProgramData") {
        dirs.push(PathBuf::from(programdata).join("Microsoft\\Windows\\Start Menu\\Programs"));
    }
    dirs
}

/// Build the launcher index (cached by the daemon, rebuilt on request).
pub fn scan_launcher() -> Vec<LauncherEntry> {
    let mut out = builtin_entries();
    for dir in start_menu_dirs() {
        scan_dir(&dir, 0, &mut out);
    }
    // De-duplicate by id, keep first.
    let mut seen = std::collections::HashSet::new();
    out.retain(|e| seen.insert(e.id.clone()));
    out.truncate(MAX_ENTRIES);
    out
}

/// Filter entries by a case-insensitive substring on name/category. Empty query returns all.
pub fn query(entries: &[LauncherEntry], raw: &str) -> Vec<LauncherEntry> {
    let needle = raw.trim().to_lowercase();
    if needle.is_empty() {
        return entries.iter().take(12).cloned().collect();
    }
    let mut out: Vec<LauncherEntry> = entries
        .iter()
        .filter(|e| {
            e.name.to_lowercase().contains(&needle) || e.category.to_lowercase().contains(&needle)
        })
        .cloned()
        .collect();
    out.truncate(12);
    out
}

/// Validate an exec target. Only known system commands, `ms-settings:` and existing files
/// inside the user/system Start Menu (or `.exe/.bat/.cmd/.lnk/.url`) are accepted.
pub fn is_safe_exec(exec: &str) -> bool {
    let e = exec.trim();
    if e.is_empty() || e.len() > 512 || e.contains('\n') || e.contains('\r') || e.contains('"') {
        return false;
    }
    if e == "hyprlandcypher:settings" {
        return true;
    }
    if e.starts_with("ms-settings:") {
        return e["ms-settings:".len()..].chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '?');
    }
    if e.contains("..") || e.to_ascii_lowercase().starts_with("javascript:") {
        return false;
    }
    let path = Path::new(e);
    if !path.is_absolute() {
        return false;
    }
    let ext = path.extension().and_then(|x| x.to_str()).unwrap_or("").to_ascii_lowercase();
    let win_dir = std::env::var("WINDIR").unwrap_or_else(|_| "C:\\Windows".to_string()).to_lowercase();
    let lower = e.to_ascii_lowercase();
    matches!(ext.as_str(), "lnk" | "url" | "exe" | "bat" | "cmd") && (path.is_file() || lower.starts_with(&win_dir))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builtin_launcher_entries_exist() {
        let entries = builtin_entries();
        assert!(entries.iter().any(|e| e.id == "builtin:notepad"));
        assert!(entries.iter().any(|e| e.id == "builtin:terminal"));
        assert!(entries.len() >= 5);
    }

    #[test]
    fn query_filters_and_limits() {
        let entries = vec![
            LauncherEntry { id: "1".into(), name: "Firefox".into(), exec: "x".into(), icon: "".into(), category: "Internet".into() },
            LauncherEntry { id: "2".into(), name: "Notepad".into(), exec: "y".into(), icon: "".into(), category: "Accessories".into() },
        ];
        assert_eq!(query(&entries, "fire").len(), 1);
        assert_eq!(query(&entries, "FIRE").first().unwrap().id, "1");
        assert_eq!(query(&entries, "zzz").len(), 0);
        assert_eq!(query(&entries, "  ").len(), 2);
    }

    #[test]
    fn exec_validation_blocks_dangerous_targets() {
        assert!(is_safe_exec("ms-settings:display"));
        assert!(!is_safe_exec("ms-settings:../../evil"));
        assert!(!is_safe_exec("javascript:alert(1)"));
        assert!(!is_safe_exec("calc.exe"));
        assert!(!is_safe_exec("C:\\Windows\\System32\\calc.exe -bad"));
        assert!(!is_safe_exec("cmd.exe /c del *"));
        assert!(!is_safe_exec("C:\\Users\\x\\Desktop\\..\\evil.exe"));
        assert!(!is_safe_exec(""));
        assert!(!is_safe_exec("C:\\a\".exe"));
        assert!(is_safe_exec("hyprlandcypher:settings"));
    }
}
