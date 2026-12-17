//! Preferences model, defaults and validation. File access lives in [`io`].

pub mod io;

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

use crate::shortcuts::{ShortcutConfig, sanitize_shortcuts};
use crate::themes::{self, Theme};

pub const FONT_SIZE_RANGE: (u16, u16) = (6, 72);
pub const LINE_SPACING_RANGE: (f64, f64) = (1.0, 2.0);
pub const SCROLLBACK_RANGE: (i64, i64) = (0, 1_000_000);
pub const PADDING_RANGE: (i32, i32) = (0, 64);
pub const CURSOR_SHAPES: [&str; 3] = ["block", "ibeam", "underline"];
pub const BELL_MODES: [&str; 2] = ["none", "audible"];
pub const CLOSE_LAST_TAB: [&str; 2] = ["replace", "close"];
pub const NEW_TAB_DIRECTORY: [&str; 2] = ["configured", "current"];

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct AppConfig {
    pub theme: String,
    /// Copy of the selected user theme, so that an exported file is self-contained.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub custom_theme: Option<Theme>,
    pub typography: TypographyConfig,
    pub terminal: TerminalConfig,
    pub colors: ColorConfig,
    pub behavior: BehaviorConfig,
    pub shortcuts: ShortcutConfig,
    pub window: WindowConfig,
    pub security: SecurityConfig,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct TypographyConfig {
    pub font_family: String,
    pub font_size: u16,
    pub line_spacing: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct TerminalConfig {
    pub default_shell: String,
    pub startup_directory: String,
    pub scrollback_limit: i64,
    pub cursor_shape: String,
    pub cursor_blinking: bool,
    pub bell: String,
    pub padding: i32,
    pub login_shell: bool,
    pub scroll_on_output: bool,
    pub bold_is_bright: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct ColorConfig {
    pub background: String,
    pub foreground: String,
    pub cursor: String,
    pub selection: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct BehaviorConfig {
    /// Ask before closing a terminal in which a command is still running.
    pub confirm_close: bool,
    pub close_last_tab: String,
    pub new_terminal_directory: String,
    pub copy_on_selection: bool,
    pub close_on_exit: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct WindowConfig {
    pub width: i32,
    pub height: i32,
    pub maximized: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct SecurityConfig {
    pub hud: bool,
    pub privilege_alerts: bool,
    pub paste_guard: bool,
    pub network_panel: bool,
    pub banner: bool,
}

impl Default for SecurityConfig {
    fn default() -> Self {
        Self {
            hud: true,
            privilege_alerts: true,
            paste_guard: true,
            network_panel: true,
            banner: true,
        }
    }
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            theme: themes::DEFAULT_THEME.into(),
            custom_theme: None,
            typography: TypographyConfig::default(),
            terminal: TerminalConfig::default(),
            colors: ColorConfig::default(),
            behavior: BehaviorConfig::default(),
            shortcuts: ShortcutConfig::default(),
            window: WindowConfig::default(),
            security: SecurityConfig::default(),
        }
    }
}

impl Default for TypographyConfig {
    fn default() -> Self {
        Self {
            font_family: "Monospace".into(),
            font_size: 11,
            line_spacing: 1.0,
        }
    }
}

impl Default for TerminalConfig {
    fn default() -> Self {
        Self {
            default_shell: user_shell(),
            startup_directory: home_dir().to_string_lossy().into_owned(),
            scrollback_limit: 10_000,
            cursor_shape: "block".into(),
            cursor_blinking: true,
            bell: "none".into(),
            padding: 4,
            login_shell: true,
            scroll_on_output: false,
            bold_is_bright: false,
        }
    }
}

impl Default for ColorConfig {
    fn default() -> Self {
        Self::from_theme(&themes::cybersecurity())
    }
}

impl ColorConfig {
    pub fn from_theme(theme: &Theme) -> Self {
        Self {
            background: theme.terminal_background.clone(),
            foreground: theme.terminal_foreground.clone(),
            cursor: theme.cursor.clone(),
            selection: theme.selection.clone(),
        }
    }
}

impl Default for BehaviorConfig {
    fn default() -> Self {
        Self {
            confirm_close: true,
            close_last_tab: "replace".into(),
            new_terminal_directory: "configured".into(),
            copy_on_selection: false,
            close_on_exit: false,
        }
    }
}

impl Default for WindowConfig {
    fn default() -> Self {
        Self {
            width: 1000,
            height: 660,
            maximized: false,
        }
    }
}

pub fn home_dir() -> PathBuf {
    dirs::home_dir().unwrap_or_else(|| PathBuf::from("/"))
}

/// The user's `$SHELL` when it exists, otherwise a system shell.
pub fn user_shell() -> String {
    std::env::var("SHELL")
        .ok()
        .filter(|shell| Path::new(shell).is_file())
        .unwrap_or_else(|| {
            if Path::new("/bin/bash").is_file() {
                "/bin/bash".into()
            } else {
                "/bin/sh".into()
            }
        })
}

/// Shells offered in the preferences: `$SHELL` first, then `/etc/shells`.
pub fn detect_shells() -> Vec<String> {
    let listed = std::fs::read_to_string("/etc/shells").unwrap_or_default();
    let mut shells: Vec<String> = Vec::new();
    let candidates = std::iter::once(user_shell()).chain(
        listed
            .lines()
            .map(str::trim)
            .filter(|line| line.starts_with('/'))
            .map(String::from),
    );
    for shell in candidates {
        let path = Path::new(&shell);
        let Some(name) = path.file_name() else {
            continue;
        };
        let duplicate = shells
            .iter()
            .any(|known| Path::new(known).file_name() == Some(name));
        if path.is_file() && name != "rbash" && !duplicate {
            shells.push(shell);
        }
    }
    shells
}

/// Rewrites values written by earlier NEXTERM versions.
pub fn migrate(config: &mut AppConfig) {
    if config.theme == "Light" {
        config.theme = themes::DEFAULT_THEME.into();
        config.colors = ColorConfig::default();
    }
    if config.behavior.new_terminal_directory == "home" {
        config.behavior.new_terminal_directory = "configured".into();
    }
}

fn check<T: PartialOrd + Copy + std::fmt::Display>(
    value: &mut T,
    (min, max): (T, T),
    name: &str,
    problems: &mut Vec<String>,
) {
    if !(*value >= min && *value <= max) {
        problems.push(format!("{name} must be between {min} and {max}"));
        *value = if *value > max { max } else { min };
    }
}

fn check_choice(value: &mut String, choices: &[&str], name: &str, problems: &mut Vec<String>) {
    if !choices.contains(&value.as_str()) {
        problems.push(format!("{name} must be one of: {}", choices.join(", ")));
        *value = choices[0].into();
    }
}

fn check_color(value: &mut String, fallback: &str, name: &str, problems: &mut Vec<String>) {
    if !themes::is_color(value) {
        problems.push(format!("{name} is not a valid color: {value:?}"));
        *value = fallback.into();
    }
}

/// Repairs every invalid value and describes each repair.
pub fn sanitize(config: &mut AppConfig) -> Vec<String> {
    let mut problems = Vec::new();
    let defaults = AppConfig::default();
    let typography = &mut config.typography;
    check(
        &mut typography.font_size,
        FONT_SIZE_RANGE,
        "font_size",
        &mut problems,
    );
    check(
        &mut typography.line_spacing,
        LINE_SPACING_RANGE,
        "line_spacing",
        &mut problems,
    );
    if typography.font_family.trim().is_empty() {
        problems.push("font_family is empty".into());
        typography.font_family = defaults.typography.font_family.clone();
    }

    let terminal = &mut config.terminal;
    check(
        &mut terminal.scrollback_limit,
        SCROLLBACK_RANGE,
        "scrollback_limit",
        &mut problems,
    );
    check(
        &mut terminal.padding,
        PADDING_RANGE,
        "padding",
        &mut problems,
    );
    check_choice(
        &mut terminal.cursor_shape,
        &CURSOR_SHAPES,
        "cursor_shape",
        &mut problems,
    );
    check_choice(&mut terminal.bell, &BELL_MODES, "bell", &mut problems);
    if !Path::new(&terminal.default_shell).is_absolute() {
        problems.push("default_shell must be an absolute path".into());
        terminal.default_shell = defaults.terminal.default_shell.clone();
    }
    if !Path::new(&terminal.startup_directory).is_absolute() {
        problems.push("startup_directory must be an absolute path".into());
        terminal.startup_directory = defaults.terminal.startup_directory.clone();
    }

    let colors = &mut config.colors;
    let fallback = &defaults.colors;
    check_color(
        &mut colors.background,
        &fallback.background,
        "background",
        &mut problems,
    );
    check_color(
        &mut colors.foreground,
        &fallback.foreground,
        "foreground",
        &mut problems,
    );
    check_color(
        &mut colors.cursor,
        &fallback.cursor,
        "cursor",
        &mut problems,
    );
    check_color(
        &mut colors.selection,
        &fallback.selection,
        "selection",
        &mut problems,
    );

    let behavior = &mut config.behavior;
    check_choice(
        &mut behavior.close_last_tab,
        &CLOSE_LAST_TAB,
        "close_last_tab",
        &mut problems,
    );
    check_choice(
        &mut behavior.new_terminal_directory,
        &NEW_TAB_DIRECTORY,
        "new_terminal_directory",
        &mut problems,
    );

    if config
        .custom_theme
        .as_ref()
        .is_some_and(|theme| !theme.is_valid())
    {
        problems.push("custom_theme contains an invalid color or name".into());
        config.custom_theme = None;
    }
    problems.extend(sanitize_shortcuts(&mut config.shortcuts));
    config.window.width = config.window.width.clamp(360, 16_000);
    config.window.height = config.window.height.clamp(240, 16_000);
    problems
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_are_valid() {
        let mut config = AppConfig::default();
        assert!(sanitize(&mut config).is_empty());
        assert_eq!(config, AppConfig::default());
    }

    #[test]
    fn invalid_values_are_repaired_and_reported() {
        let mut config = AppConfig::default();
        config.typography.font_size = 999;
        config.typography.line_spacing = f64::NAN;
        config.terminal.padding = -20;
        config.terminal.cursor_shape = "star".into();
        config.colors.cursor = "green; }".into();
        assert_eq!(sanitize(&mut config).len(), 5);
        assert_eq!(config.typography.font_size, 72);
        assert_eq!(config.terminal.padding, 0);
        assert_eq!(config.terminal.cursor_shape, "block");
        assert!(sanitize(&mut config).is_empty());
    }

    #[test]
    fn legacy_values_are_migrated() {
        let mut config = AppConfig::default();
        config.theme = "Light".into();
        config.colors.background = "#ffffff".into();
        config.behavior.new_terminal_directory = "home".into();
        migrate(&mut config);
        assert_eq!(config, AppConfig::default());
    }
}
