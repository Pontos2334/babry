//! 工作台和编辑器共用的快捷键格式。键名只允许可映射到 niri / XKB 的按键。
use smithay_client_toolkit::seat::keyboard::Keysym;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Shortcuts {
    pub pin: String,
    pub close_pins: String,
    pub copy_save: String,
}

impl Default for Shortcuts {
    fn default() -> Self {
        Self {
            pin: "Ctrl+1".into(),
            close_pins: "Ctrl+grave".into(),
            copy_save: "Space".into(),
        }
    }
}

impl Shortcuts {
    pub fn validate(&self) -> Result<(), String> {
        let keys = [&self.pin, &self.close_pins, &self.copy_save];
        for (i, key) in keys.iter().enumerate() {
            if key.is_empty() {
                continue;
            }
            if keys[..i].contains(key) {
                return Err("快捷键重复，请换一个组合".into());
            }
            let tail = key.strip_prefix("Ctrl+").unwrap_or(key);
            let tail = tail.strip_prefix("Alt+").unwrap_or(tail);
            let tail = tail.strip_prefix("Shift+").unwrap_or(tail);
            let function = function_key(tail).is_some();
            let valid = tail == "grave"
                || tail == "Space"
                || function
                || (tail.len() == 1
                    && (tail.as_bytes()[0].is_ascii_uppercase()
                        || tail.as_bytes()[0].is_ascii_digit()));
            if !valid
                || (!key.starts_with("Ctrl+")
                    && !key.starts_with("Alt+")
                    && !function
                    && !(i == 2 && *key == "Space"))
            {
                return Err("请使用 Ctrl 或 Alt 组合键，或 F1–F12".into());
            }
            if matches!(
                key.as_str(),
                "Ctrl+S" | "Ctrl+C" | "Ctrl+Z" | "Ctrl+Y" | "Ctrl+Shift+Z"
            ) {
                return Err("该组合键已用于保存、复制或撤销操作".into());
            }
        }
        Ok(())
    }
}

fn function_key(key: &str) -> Option<u32> {
    let n = key.strip_prefix('F')?.parse::<u32>().ok()?;
    ((1..=12).contains(&n) && key == format!("F{n}")).then_some(n)
}

/// 把 US 键盘 Shift 组合产生的符号还原为标准主键值，供录键与 XKB 匹配共用。
pub fn unshift_symbol(ch: char) -> Option<&'static str> {
    match ch {
        '~' => Some("grave"),
        '!' => Some("1"),
        '@' => Some("2"),
        '#' => Some("3"),
        '$' => Some("4"),
        '%' => Some("5"),
        '^' => Some("6"),
        '&' => Some("7"),
        '*' => Some("8"),
        '(' => Some("9"),
        ')' => Some("0"),
        _ => None,
    }
}

pub fn matches_key(shortcut: &str, key: Keysym, ctrl: bool, alt: bool, shift: bool) -> bool {
    let mut name = shortcut;
    for (prefix, pressed) in [("Ctrl+", ctrl), ("Alt+", alt), ("Shift+", shift)] {
        if name.starts_with(prefix) != pressed {
            return false;
        }
        name = name.strip_prefix(prefix).unwrap_or(name);
    }
    match name {
        "Space" => key == Keysym::space,
        "grave" => matches!(key, Keysym::grave | Keysym::asciitilde),
        s if s.len() == 1 => char::from_u32(key.raw()).is_some_and(|c| {
            let expected = s.as_bytes()[0] as char;
            c.to_ascii_uppercase() == expected
                || (shift
                    && unshift_symbol(c).is_some_and(|digit| digit.as_bytes() == [expected as u8]))
        }),
        _ => function_key(name).is_some_and(|n| key.raw() == Keysym::F1.raw() + n - 1),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn defaults_and_modifiers() {
        let mut s = Shortcuts::default();
        s.validate().unwrap();
        assert!(matches_key(&s.pin, Keysym::_1, true, false, false));
        assert!(matches_key(
            "Ctrl+Shift+1",
            Keysym::exclam,
            true,
            false,
            true
        ));
        assert!(matches_key(
            "Ctrl+Shift+grave",
            Keysym::asciitilde,
            true,
            false,
            true
        ));
        assert!(!matches_key(
            "Ctrl+1",
            Keysym::exclam,
            true,
            false,
            false
        ));
        assert!(matches_key(
            &s.copy_save,
            Keysym::space,
            false,
            false,
            false
        ));
        assert!(!matches_key(
            &s.copy_save,
            Keysym::space,
            true,
            false,
            false
        ));
        assert!(matches_key("Alt+F9", Keysym::F9, false, true, false));
        for bad in ["Ctrl+1", "Ctrl+C", "Ctrl+F04", "A", "Ctrl+A\"", "Ctrl+1\n"] {
            s.copy_save = bad.into();
            assert!(s.validate().is_err());
        }
    }
}
