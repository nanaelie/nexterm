//! Built-in and user themes. All of them are dark.

mod css;

pub use css::apply;

use serde::{Deserialize, Serialize};
use std::fs;
use std::io;
use std::path::PathBuf;

use crate::config::AppConfig;
use crate::config::io::{config_dir, write_atomic};

pub const DEFAULT_THEME: &str = "Cybersecurity";

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Theme {
    pub name: String,
    pub background: String,
    pub secondary: String,
    pub foreground: String,
    pub muted: Option<String>,
    pub accent: String,
    pub border: String,
    pub terminal_background: String,
    pub terminal_foreground: String,
    pub cursor: String,
    pub selection: String,
    pub ansi: [String; 16],
}

pub fn is_color(value: &str) -> bool {
    gtk4::gdk::RGBA::parse(value).is_ok()
}

impl Theme {
    /// Colors end up in a style sheet, so every one of them must parse.
    pub fn is_valid(&self) -> bool {
        !self.name.trim().is_empty()
            && [
                &self.background,
                &self.secondary,
                &self.foreground,
                &self.accent,
                &self.border,
                &self.terminal_background,
                &self.terminal_foreground,
                &self.cursor,
                &self.selection,
            ]
            .into_iter()
            .chain(self.muted.as_ref())
            .chain(self.ansi.iter())
            .all(|color| is_color(color))
    }
}

fn is_builtin(name: &str) -> bool {
    builtins().iter().any(|theme| theme.name == name)
}

/// Built-in themes followed by the valid user themes, plus load errors.
pub fn available(config: &AppConfig) -> (Vec<Theme>, Vec<String>) {
    let mut themes = builtins();
    let (custom, errors) = load_custom_themes();
    for theme in custom.into_iter().chain(config.custom_theme.clone()) {
        if !themes.iter().any(|known| known.name == theme.name) {
            themes.push(theme);
        }
    }
    (themes, errors)
}

/// The selected theme with the user's terminal colors applied.
pub fn resolve(config: &AppConfig) -> Theme {
    let embedded = config
        .custom_theme
        .clone()
        .filter(|theme| theme.name == config.theme && !is_builtin(&theme.name));
    let mut theme = embedded
        .or_else(|| {
            available(config)
                .0
                .into_iter()
                .find(|theme| theme.name == config.theme)
        })
        .unwrap_or_else(cybersecurity);
    theme.terminal_background = config.colors.background.clone();
    theme.terminal_foreground = config.colors.foreground.clone();
    theme.cursor = config.colors.cursor.clone();
    theme.selection = config.colors.selection.clone();
    theme
}

fn themes_dir() -> io::Result<PathBuf> {
    Ok(config_dir()?.join("themes"))
}

fn load_custom_themes() -> (Vec<Theme>, Vec<String>) {
    let mut themes = Vec::new();
    let mut errors = Vec::new();
    let entries = match themes_dir().and_then(fs::read_dir) {
        Ok(entries) => entries,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return (themes, errors),
        Err(error) => return (themes, vec![format!("Could not list themes: {error}")]),
    };
    for path in entries.flatten().map(|entry| entry.path()) {
        if path.extension().is_none_or(|extension| extension != "toml") {
            continue;
        }
        let theme = fs::read_to_string(&path)
            .ok()
            .and_then(|text| toml::from_str::<Theme>(&text).ok())
            .filter(Theme::is_valid);
        match theme {
            Some(theme) => themes.push(theme),
            None => errors.push(format!("Invalid theme file: {}", path.display())),
        }
    }
    themes.sort_by(|a, b| a.name.cmp(&b.name));
    (themes, errors)
}

/// Saves the current look as a user theme and returns the file path.
pub fn save_custom_theme(theme: &Theme) -> io::Result<PathBuf> {
    let mut theme = theme.clone();
    if is_builtin(&theme.name) {
        theme.name = format!("{} (custom)", theme.name);
    }
    let file: String = theme
        .name
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect();
    let path = themes_dir()?.join(format!("{}.toml", file.to_lowercase()));
    let text = toml::to_string_pretty(&theme)
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
    write_atomic(&path, &text)?;
    Ok(path)
}

#[allow(clippy::too_many_arguments)]
fn theme(
    name: &str,
    [background, secondary, foreground, muted, accent, border]: [&str; 6],
    [cursor, selection]: [&str; 2],
    ansi: [&str; 16],
) -> Theme {
    Theme {
        name: name.into(),
        background: background.into(),
        secondary: secondary.into(),
        foreground: foreground.into(),
        muted: Some(muted.into()),
        accent: accent.into(),
        border: border.into(),
        terminal_background: background.into(),
        terminal_foreground: foreground.into(),
        cursor: cursor.into(),
        selection: selection.into(),
        ansi: ansi.map(String::from),
    }
}

pub fn cybersecurity() -> Theme {
    theme(
        DEFAULT_THEME,
        [
            "#080d0a", "#0f1a14", "#e6f5ed", "#82968b", "#00ff9f", "#1b3026",
        ],
        ["#00ff9f", "#1f4d37"],
        [
            "#1b2620", "#ff4d6d", "#00cc7f", "#ffbd4a", "#4aa8ff", "#c38bff", "#2fd6d0", "#c5d6cd",
            "#5a6e63", "#ff7a91", "#00ff9f", "#ffd27f", "#82c4ff", "#d9b3ff", "#6ff2ec", "#f4fff9",
        ],
    )
}

pub fn builtins() -> Vec<Theme> {
    vec![
        cybersecurity(),
        theme(
            "Midnight",
            [
                "#07111f", "#0d1b2a", "#dce8f5", "#7d90a8", "#58a6ff", "#1f3b5c",
            ],
            ["#58a6ff", "#24476e"],
            [
                "#16263a", "#ff6b6b", "#5fd38d", "#e3b341", "#58a6ff", "#bc8cff", "#39c5cf",
                "#c0cfe0", "#546a85", "#ff9b9b", "#8ff0b0", "#f5d076", "#8cc4ff", "#d7b8ff",
                "#76e3ea", "#f5faff",
            ],
        ),
        theme(
            "Dracula",
            [
                "#282a36", "#343746", "#f8f8f2", "#9aa0bc", "#bd93f9", "#44475a",
            ],
            ["#ff79c6", "#44475a"],
            [
                "#21222c", "#ff5555", "#50fa7b", "#f1fa8c", "#bd93f9", "#ff79c6", "#8be9fd",
                "#f8f8f2", "#6272a4", "#ff6e6e", "#69ff94", "#ffffa5", "#d6acff", "#ff92df",
                "#a4ffff", "#ffffff",
            ],
        ),
        theme(
            "Nord",
            [
                "#2e3440", "#3b4252", "#d8dee9", "#8f9bb3", "#88c0d0", "#4c566a",
            ],
            ["#88c0d0", "#4c566a"],
            [
                "#3b4252", "#bf616a", "#a3be8c", "#ebcb8b", "#81a1c1", "#b48ead", "#88c0d0",
                "#e5e9f0", "#616e88", "#d57780", "#b7d19f", "#f4dca6", "#9bbbdc", "#caa6c4",
                "#8fdcd9", "#eceff4",
            ],
        ),
        theme(
            "Amber",
            [
                "#110d07", "#1c160c", "#f3e3c3", "#9c8a68", "#ffb000", "#3a2d14",
            ],
            ["#ffb000", "#4a3810"],
            [
                "#241d10", "#ff5f4d", "#9fc93c", "#ffb000", "#6c9ef8", "#d58bd0", "#4fc1b0",
                "#e0d0ae", "#6e6047", "#ff8a7a", "#bfe85f", "#ffd060", "#9cc0ff", "#efb0ea",
                "#83e3d3", "#fff6e0",
            ],
        ),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builtin_themes_are_valid_and_distinct() {
        let themes = builtins();
        assert!(themes.iter().all(Theme::is_valid));
        for (index, theme) in themes.iter().enumerate() {
            assert!(
                themes[index + 1..]
                    .iter()
                    .all(|other| other.name != theme.name
                        && other.terminal_background != theme.terminal_background)
            );
        }
    }

    #[test]
    fn user_colors_override_the_theme() {
        let mut config = AppConfig::default();
        config.colors.cursor = "#123456".into();
        assert_eq!(resolve(&config).cursor, "#123456");
    }
}
