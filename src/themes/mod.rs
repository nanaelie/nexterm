use gtk4 as gtk;
use serde::{Deserialize, Serialize};
use std::fs;
use std::io;
use std::path::PathBuf;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Theme {
    pub name: String,
    pub background: String,
    pub secondary: String,
    pub foreground: String,
    pub accent: String,
    pub border: String,
    pub terminal_background: String,
    pub terminal_foreground: String,
    pub cursor: String,
    pub selection: String,
    pub ansi: [String; 16],
}

impl Theme {
    pub fn css(&self) -> String {
        format!(
            r"
            window, dialog {{ background: {bg}; color: {fg}; }}
            headerbar {{ background: {bg}; color: {fg}; border: none; box-shadow: none; min-height: 52px; padding: 0 12px; }}
            headerbar:backdrop {{ background: {bg}; }}
            .brand {{ color: {accent}; font-size: 17px; font-weight: bold; letter-spacing: 2px; }}
            .subtitle {{ color: {fg}; opacity: 0.55; font-size: 10px; letter-spacing: 1px; }}
            .header-button {{ background: transparent; color: {accent}; border: none; border-radius: 6px; padding: 7px 12px; box-shadow: none; }}
            .header-button:hover {{ background: {secondary}; }}
            notebook, notebook > stack {{ background: {bg}; border: none; }}
            notebook > header {{ background: {bg}; border-bottom: 1px solid {border}; }}
            notebook tab {{ background: {bg}; color: {fg}; padding: 9px 12px 9px 18px; border: none; }}
            notebook tab:checked {{ background: {secondary}; color: {accent}; box-shadow: inset 0 -2px {accent}; }}
            .tab-close {{ background: transparent; color: {fg}; border: none; border-radius: 4px; padding: 0 5px; min-width: 20px; min-height: 20px; box-shadow: none; }}
            .tab-close:hover {{ background: #382020; color: #ff5555; }}
            .search-bar {{ background: {secondary}; border-bottom: 1px solid {border}; padding: 6px; }}
            entry {{ background: {secondary}; color: {fg}; border: 1px solid {border}; border-radius: 6px; padding: 7px; }}
            button {{ color: {accent}; }}
            ",
            bg = self.background,
            fg = self.foreground,
            accent = self.accent,
            secondary = self.secondary,
            border = self.border,
        )
    }

    pub fn apply(&self) {
        let provider = gtk::CssProvider::new();
        provider.load_from_data(&self.css());
        if let Some(display) = gtk::gdk::Display::default() {
            gtk::style_context_add_provider_for_display(
                &display,
                &provider,
                gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
            );
        }
    }

    pub fn by_name(name: &str) -> Option<Self> {
        if let Some(theme) = builtins().into_iter().find(|theme| theme.name == name) {
            return Some(theme);
        }
        let (custom, _) = load_custom_themes();
        custom.into_iter().find(|theme| theme.name == name)
    }
}

pub fn builtins() -> Vec<Theme> {
    vec![
        cybersecurity(),
        Theme {
            name: "Midnight".into(),
            background: "#07111f".into(),
            secondary: "#0d1b2a".into(),
            foreground: "#dce8f5".into(),
            accent: "#58a6ff".into(),
            border: "#1f3b5c".into(),
            terminal_background: "#07111f".into(),
            terminal_foreground: "#dce8f5".into(),
            cursor: "#58a6ff".into(),
            selection: "#1f3b5c".into(),
            ansi: ansi_palette("#1d1f21", "#ff6b6b", "#7ee787", "#e3b341", "#58a6ff", "#d2a8ff", "#39c5cf", "#c9d1d9"),
        },
        Theme {
            name: "Dracula".into(),
            background: "#282a36".into(),
            secondary: "#343746".into(),
            foreground: "#f8f8f2".into(),
            accent: "#bd93f9".into(),
            border: "#44475a".into(),
            terminal_background: "#282a36".into(),
            terminal_foreground: "#f8f8f2".into(),
            cursor: "#ff79c6".into(),
            selection: "#44475a".into(),
            ansi: ansi_palette("#21222c", "#ff5555", "#50fa7b", "#f1fa8c", "#bd93f9", "#ff79c6", "#8be9fd", "#f8f8f2"),
        },
        Theme {
            name: "Nord".into(),
            background: "#2e3440".into(),
            secondary: "#3b4252".into(),
            foreground: "#d8dee9".into(),
            accent: "#88c0d0".into(),
            border: "#4c566a".into(),
            terminal_background: "#2e3440".into(),
            terminal_foreground: "#d8dee9".into(),
            cursor: "#88c0d0".into(),
            selection: "#434c5e".into(),
            ansi: ansi_palette("#3b4252", "#bf616a", "#a3be8c", "#ebcb8b", "#81a1c1", "#b48ead", "#88c0d0", "#e5e9f0"),
        },
        Theme {
            name: "Light".into(),
            background: "#f7f9f8".into(),
            secondary: "#e9efec".into(),
            foreground: "#1d2822".into(),
            accent: "#007a4d".into(),
            border: "#c7d2cb".into(),
            terminal_background: "#ffffff".into(),
            terminal_foreground: "#1d2822".into(),
            cursor: "#007a4d".into(),
            selection: "#bcdcca".into(),
            ansi: ansi_palette("#1d2822", "#b42318", "#198754", "#8a6d00", "#0969da", "#8250df", "#0f7c82", "#ffffff"),
        },
    ]
}

pub fn cybersecurity() -> Theme {
    Theme {
        name: "Cybersecurity".into(),
        background: "#080d0a".into(),
        secondary: "#101b14".into(),
        foreground: "#d7e5dc".into(),
        accent: "#00ff9f".into(),
        border: "#1d3829".into(),
        terminal_background: "#080d0a".into(),
        terminal_foreground: "#d7e5dc".into(),
        cursor: "#00ff9f".into(),
        selection: "#245339".into(),
        ansi: ansi_palette("#080d0a", "#ff5555", "#50fa7b", "#f1fa8c", "#58a6ff", "#bd93f9", "#8be9fd", "#d7e5dc"),
    }
}

pub fn themes_dir() -> io::Result<PathBuf> {
    let base = dirs::config_dir().ok_or_else(|| {
        io::Error::new(io::ErrorKind::NotFound, "Could not locate the config directory")
    })?;
    Ok(base.join("nexterm").join("themes"))
}

pub fn load_custom_themes() -> (Vec<Theme>, Option<String>) {
    let dir = match themes_dir() {
        Ok(dir) => dir,
        Err(error) => return (Vec::new(), Some(error.to_string())),
    };
    if !dir.exists() {
        return (Vec::new(), None);
    }
    let mut themes = Vec::new();
    let mut errors = Vec::new();
    if let Ok(entries) = fs::read_dir(dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().and_then(|extension| extension.to_str()) != Some("toml") {
                continue;
            }
            let result = fs::read_to_string(&path)
                .map_err(|error| error.to_string())
                .and_then(|text| {
                    toml::from_str::<Theme>(&text).map_err(|error| error.to_string())
                });
            match result {
                Ok(theme) => themes.push(theme),
                Err(_) => errors.push(format!("Could not load {}", path.display())),
            }
        }
    }
    (
        themes,
        if errors.is_empty() {
            None
        } else {
            Some(errors.join("; "))
        },
    )
}

pub fn save_custom_theme(theme: &Theme) -> io::Result<PathBuf> {
    let dir = themes_dir()?;
    fs::create_dir_all(&dir)?;
    let safe_name: String = theme
        .name
        .chars()
        .map(|character| {
            if character.is_ascii_alphanumeric() || character == '-' || character == '_' {
                character
            } else {
                '-'
            }
        })
        .collect();
    let path = dir.join(format!("{}.toml", safe_name.to_lowercase()));
    let text = toml::to_string_pretty(theme)
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
    fs::write(&path, text)?;
    Ok(path)
}

fn ansi_palette(black: &str, red: &str, green: &str, yellow: &str, blue: &str, magenta: &str, cyan: &str, white: &str) -> [String; 16] {
    [
        black.into(), red.into(), green.into(), yellow.into(), blue.into(), magenta.into(), cyan.into(), white.into(),
        "#46504b".into(), red.into(), green.into(), yellow.into(), blue.into(), magenta.into(), cyan.into(), "#f8f8f2".into(),
    ]
}