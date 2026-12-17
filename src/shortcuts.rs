//! Configurable keyboard shortcuts, stored as GTK accelerator strings.

use gtk4::prelude::*;
use serde::{Deserialize, Serialize};

macro_rules! shortcuts {
    ($($field:ident, $action:literal, $label:literal, $default:literal;)*) => {
        #[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
        #[serde(default)]
        pub struct ShortcutConfig {
            $(pub $field: String,)*
        }

        impl Default for ShortcutConfig {
            fn default() -> Self {
                Self { $($field: $default.into(),)* }
            }
        }

        impl ShortcutConfig {
            /// `(window action, label, accelerator)` for every shortcut.
            pub fn entries(&self) -> Vec<(&'static str, &'static str, &str)> {
                vec![$(($action, $label, self.$field.as_str()),)*]
            }

            pub fn set(&mut self, action: &str, accel: String) {
                match action {
                    $($action => self.$field = accel,)*
                    _ => {}
                }
            }
        }
    };
}

shortcuts! {
    new_tab, "new-tab", "New tab", "<Control><Shift>t";
    close_tab, "close-tab", "Close tab", "<Control><Shift>w";
    previous_tab, "previous-tab", "Previous tab", "<Control>Page_Up";
    next_tab, "next-tab", "Next tab", "<Control>Page_Down";
    copy, "copy", "Copy", "<Control><Shift>c";
    paste, "paste", "Paste", "<Control><Shift>v";
    search, "search", "Search", "<Control><Shift>f";
    network_panel, "network-panel", "Network panel", "<Control><Shift>n";
    settings, "settings", "Settings", "<Control>comma";
    fullscreen, "fullscreen", "Fullscreen", "F11";
    font_increase, "font-increase", "Larger font", "<Control>plus";
    font_decrease, "font-decrease", "Smaller font", "<Control>minus";
    font_reset, "font-reset", "Reset font size", "<Control>0";
}

/// Canonical form used to compare accelerators, or why it cannot be used.
/// Plain Ctrl+letter and Alt+letter are refused: they belong to the shell.
pub fn normalize(accel: &str) -> Result<String, &'static str> {
    let (mut control, mut shift, mut alt) = (false, false, false);
    let mut rest = accel;
    while let Some(tail) = rest.strip_prefix('<') {
        let (modifier, tail) = tail.split_once('>').ok_or("malformed shortcut")?;
        match modifier.to_ascii_lowercase().as_str() {
            "control" | "primary" | "ctrl" => control = true,
            "shift" => shift = true,
            "alt" => alt = true,
            _ => return Err("only Ctrl, Shift and Alt are supported"),
        }
        rest = tail;
    }
    let key = rest.to_ascii_lowercase();
    if key.is_empty() || !key.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
        return Err("unsupported key");
    }
    let function_key = key
        .strip_prefix('f')
        .and_then(|number| number.parse::<u8>().ok())
        .is_some_and(|number| (1..=12).contains(&number));
    let safe_with_control = key.chars().all(|c| c.is_ascii_digit())
        || [
            "page_up",
            "page_down",
            "plus",
            "minus",
            "equal",
            "comma",
            "period",
            "tab",
            "insert",
            "home",
            "end",
            "kp_add",
            "kp_subtract",
        ]
        .contains(&key.as_str());
    if !(function_key || control && (shift || alt || safe_with_control)) {
        return Err("use Ctrl+Shift, Ctrl+Alt or a function key to avoid shell conflicts");
    }
    Ok(format!("{control}{shift}{alt}{key}"))
}

/// Disables invalid or duplicated shortcuts and describes what was wrong.
pub fn sanitize_shortcuts(config: &mut ShortcutConfig) -> Vec<String> {
    let mut problems = Vec::new();
    let mut seen = std::collections::HashSet::new();
    let entries: Vec<_> = config
        .entries()
        .into_iter()
        .map(|(action, label, accel)| (action, label, accel.to_string()))
        .collect();
    for (action, label, accel) in entries {
        if accel.is_empty() {
            continue;
        }
        let problem = match normalize(&accel) {
            Ok(key) if !seen.contains(&key) => {
                seen.insert(key);
                continue;
            }
            Ok(_) => "already used by another action",
            Err(reason) => reason,
        };
        problems.push(format!("Shortcut \"{label}\" ({accel}): {problem}"));
        config.set(action, String::new());
    }
    problems
}

pub fn apply(application: &gtk4::Application, config: &ShortcutConfig) {
    for (action, _, accel) in config.entries() {
        let mut accels = vec![accel];
        // The unshifted and keypad keys also zoom while the default is in use.
        if action == "font-increase" && accel == "<Control>plus" {
            accels.extend(["<Control>equal", "<Control>KP_Add"]);
        }
        if action == "font-decrease" && accel == "<Control>minus" {
            accels.push("<Control>KP_Subtract");
        }
        accels.retain(|accel| !accel.is_empty());
        application.set_accels_for_action(&format!("win.{action}"), &accels);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_are_usable_and_unique() {
        let mut config = ShortcutConfig::default();
        assert!(sanitize_shortcuts(&mut config).is_empty());
    }

    #[test]
    fn shell_keys_are_refused() {
        for accel in ["<Control>c", "<Alt>b", "a", "<Shift>a", "<Control>space"] {
            assert!(normalize(accel).is_err(), "accepted {accel}");
        }
    }

    #[test]
    fn duplicates_are_disabled() {
        let mut config = ShortcutConfig::default();
        config.paste = "<Primary><Shift>C".into();
        assert_eq!(sanitize_shortcuts(&mut config).len(), 1);
        assert!(config.paste.is_empty());
    }
}
