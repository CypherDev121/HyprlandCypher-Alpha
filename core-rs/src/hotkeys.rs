//! Accelerator parsing for global hotkeys, e.g. `ALT+SHIFT+L`.

pub const MOD_ALT: u32 = 0x0001;
pub const MOD_CONTROL: u32 = 0x0002;
pub const MOD_SHIFT: u32 = 0x0004;
pub const MOD_WIN: u32 = 0x0008;
pub const MOD_NOREPEAT: u32 = 0x4000;

/// Parse `"ALT+SHIFT+L"` into `(modifiers, virtual_key)`.
pub fn parse(accelerator: &str) -> Option<(u32, u32)> {
    let parts: Vec<String> = accelerator
        .split('+')
        .map(|p| p.trim().to_ascii_uppercase())
        .filter(|p| !p.is_empty())
        .collect();
    if parts.is_empty() {
        return None;
    }
    let mut modifiers = MOD_NOREPEAT;
    let mut key: Option<u32> = None;
    for part in &parts {
        let is_modifier = match part.as_str() {
            "ALT" | "OPTION" | "MOD1" => {
                modifiers |= MOD_ALT;
                true
            }
            "CTRL" | "CONTROL" | "MOD4" => {
                modifiers |= MOD_CONTROL;
                true
            }
            "SHIFT" => {
                modifiers |= MOD_SHIFT;
                true
            }
            "WIN" | "SUPER" | "META" => {
                modifiers |= MOD_WIN;
                true
            }
            _ => false,
        };
        if is_modifier {
            continue;
        }
        if key.is_some() {
            return None;
        }
        key = Some(virtual_key(part)?);
    }
    Some((modifiers, key?))
}

fn virtual_key(name: &str) -> Option<u32> {
    let single = name.chars().next()?;
    if name.len() == 1 && (single.is_ascii_uppercase() || single.is_ascii_digit()) {
        return Some(single as u32);
    }
    if let Some(rest) = name.strip_prefix('F') {
        if let Ok(n) = rest.parse::<u32>() {
            if (1..=24).contains(&n) {
                return Some(0x70 + n - 1);
            }
        }
    }
    if name.starts_with('0') && name.len() == 2 {
        // unreachable for single digits, kept for clarity
    }
    let vk = match name {
        "SPACE" => 0x20,
        "ENTER" | "RETURN" => 0x0D,
        "TAB" => 0x09,
        "ESC" | "ESCAPE" => 0x1B,
        "BACKSPACE" => 0x08,
        "DELETE" | "DEL" => 0x2E,
        "INSERT" => 0x2D,
        "HOME" => 0x24,
        "END" => 0x23,
        "PAGEUP" => 0x21,
        "PAGEDOWN" => 0x22,
        "UP" => 0x26,
        "DOWN" => 0x28,
        "LEFT" => 0x25,
        "RIGHT" => 0x27,
        "`" | "BACKTICK" | "GRAVE" | "OEM_3" => 0xC0,
        "-" | "MINUS" => 0xBD,
        "=" | "EQUALS" => 0xBB,
        "[" | "LBRACKET" => 0xDB,
        "]" | "RBRACKET" => 0xDD,
        "," | "COMMA" => 0xBC,
        "." | "PERIOD" => 0xBE,
        "/" | "SLASH" => 0xBF,
        _ => return None,
    };
    Some(vk)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_common_accelerators() {
        assert_eq!(parse("ALT+SHIFT+L"), Some((MOD_NOREPEAT | MOD_ALT | MOD_SHIFT, 0x4C)));
        assert_eq!(parse("alt+space"), Some((MOD_NOREPEAT | MOD_ALT, 0x20)));
        assert_eq!(parse("CTRL+ALT+F5"), Some((MOD_NOREPEAT | MOD_CONTROL | MOD_ALT, 0x74)));
        assert_eq!(parse("ALT+`"), Some((MOD_NOREPEAT | MOD_ALT, 0xC0)));
        assert_eq!(parse("WIN+1"), Some((MOD_NOREPEAT | MOD_WIN, 0x31)));
    }

    #[test]
    fn rejects_invalid_accelerators() {
        assert!(parse("").is_none());
        assert!(parse("ALT+").is_none());
        assert!(parse("ALT+NOPE").is_none());
        assert!(parse("ALT+A+B").is_none());
        assert!(parse("F0").is_none());
    }
}
