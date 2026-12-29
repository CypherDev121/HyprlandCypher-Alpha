//! Input sanitizers for untrusted values (colors, ids, text, data URLs).

/// Strict allowlist for theme ids: `^[a-z0-9-]{1,40}$` (case-insensitive input).
/// Anything outside the allowlist is rejected (returns an empty string).
pub fn theme_id(input: &str) -> String {
    let out = input.trim().to_ascii_lowercase();
    if out.is_empty() || out.len() > 40 || out.starts_with('-') || out.ends_with('-') {
        return String::new();
    }
    if out.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-') {
        out
    } else {
        String::new()
    }
}

/// Keep a locale code such as `en`, `pt-BR` or `zh-CN`.
pub fn locale_code(input: &str) -> String {
    let s = input.trim();
    if s.is_empty() || s.len() > 16 {
        return String::new();
    }
    let mut parts = s.split('-');
    let lang = parts.next().unwrap_or("");
    if !(2..=3).contains(&lang.len()) || !lang.chars().all(|c| c.is_ascii_alphabetic()) {
        return String::new();
    }
    let mut out = lang.to_string();
    for part in parts {
        if !(2..=8).contains(&part.len()) || !part.chars().all(|c| c.is_ascii_alphanumeric()) {
            return String::new();
        }
        out.push('-');
        out.push_str(part);
    }
    out
}

/// Strip control characters, collapse whitespace and cap the length.
pub fn text(input: &str, max_len: usize) -> String {
    let cleaned: String = input
        .chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect();
    let collapsed = cleaned.split_whitespace().collect::<Vec<_>>().join(" ");
    collapsed.chars().take(max_len).collect()
}

/// Plain text without markup characters (`<`, `>`, backtick).
pub fn plain(input: &str, max_len: usize) -> String {
    let t = text(input, max_len);
    if t.contains('<') || t.contains('>') || t.contains('`') {
        return String::new();
    }
    t
}

/// Accept only `#RGB`, `#RRGGBB`, `#RRGGBBAA` or `rgb()/rgba()` with numeric args.
pub fn color(input: &str) -> Option<String> {
    let s = input.trim();
    if let Some(hex) = s.strip_prefix('#') {
        let ok_len = matches!(hex.len(), 3 | 4 | 6 | 8);
        if ok_len && hex.chars().all(|c| c.is_ascii_hexdigit()) {
            return Some(s.to_string());
        }
        return None;
    }
    let lower = s.to_ascii_lowercase();
    let inner = lower.strip_prefix("rgba(").or_else(|| lower.strip_prefix("rgb("))?.strip_suffix(')')?;
    let expected = if lower.starts_with("rgba(") { 4 } else { 3 };
    let parts: Vec<&str> = inner.split(',').map(|p| p.trim()).collect();
    if parts.len() != expected {
        return None;
    }
    for (i, part) in parts.iter().enumerate() {
        let ok = if i == 3 && expected == 4 {
            part.parse::<f32>().map(|v| (0.0..=1.0).contains(&v)).unwrap_or(false)
        } else {
            part.parse::<f32>().map(|v| (0.0..=255.0).contains(&v)).unwrap_or(false)
        };
        if !ok {
            return None;
        }
    }
    Some(s.to_string())
}

/// Accept only a base64 image data URL (png, jpeg or webp) up to `max_len` chars.
pub fn data_url(input: &str, max_len: usize) -> Option<String> {
    if input.is_empty() || input.len() > max_len {
        return None;
    }
    let rest = ["data:image/png;base64,", "data:image/jpeg;base64,", "data:image/webp;base64,"]
        .iter()
        .find_map(|prefix| input.strip_prefix(prefix))?;
    if rest.is_empty() {
        return None;
    }
    let ok = rest
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '/' | '='));
    if ok {
        Some(input.to_string())
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn theme_id_filters_paths() {
        assert_eq!(theme_id("../../etc/passwd"), "");
        assert_eq!(theme_id("Cyber-Lavender"), "cyber-lavender");
        assert_eq!(theme_id("Cyber-Lavender!"), "");
        assert_eq!(theme_id("---"), "");
        assert_eq!(theme_id("obsidian-dark"), "obsidian-dark");
        assert_eq!(theme_id(&"a".repeat(41)), "");
    }

    #[test]
    fn locale_code_accepts_bcp47_like() {
        assert_eq!(locale_code("pt-BR"), "pt-BR");
        assert_eq!(locale_code("zh-CN"), "zh-CN");
        assert_eq!(locale_code("en"), "en");
        assert_eq!(locale_code("english"), "");
        assert_eq!(locale_code("en-us-extra-extra"), "");
        assert_eq!(locale_code("<script>"), "");
    }

    #[test]
    fn colors_are_strict() {
        assert_eq!(color("#C9A7FF").as_deref(), Some("#C9A7FF"));
        assert_eq!(color("#abc").as_deref(), Some("#abc"));
        assert_eq!(color("rgb(10, 20, 30)").as_deref(), Some("rgb(10, 20, 30)"));
        assert_eq!(color("rgba(10,20,30,0.5)").as_deref(), Some("rgba(10,20,30,0.5)"));
        assert!(color("red; background:url(x)").is_none());
        assert!(color("#12345").is_none());
        assert!(color("rgb(1,2)").is_none());
        assert!(color("rgba(1,2,3,2)").is_none());
    }

    #[test]
    fn data_url_accepts_only_images() {
        assert!(data_url("data:image/png;base64,AAAA", 100).is_some());
        assert!(data_url("data:image/svg+xml;base64,AAAA", 100).is_none());
        assert!(data_url("data:text/html;base64,AAAA", 100).is_none());
        assert!(data_url("data:image/png;base64,<script>", 100).is_none());
        assert!(data_url("data:image/png;base64,AAAA", 5).is_none());
    }

    #[test]
    fn plain_rejects_markup() {
        assert_eq!(plain("  hello\n\tworld  ", 40), "hello world");
        assert_eq!(plain("<b>x</b>", 40), "");
    }
}
