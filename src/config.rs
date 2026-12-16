use serde::{Deserialize, Serialize};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct AppConfig {
    pub theme: String,
    pub appearance: AppearanceConfig,
    pub typography: TypographyConfig,
    pub terminal: TerminalConfig,
    pub colors: ColorConfig,
    pub behavior: BehaviorConfig,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct AppearanceConfig {
    pub window_transparency: u8,
    pub ui_density: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct TypographyConfig {
    pub font_family: String,
    pub font_size: u16,
    pub font_weight: u16,
    pub line_spacing: f32,
    pub character_spacing: f32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct TerminalConfig {
    pub default_shell: String,
    pub startup_directory: String,
    pub scrollback_limit: i64,
    pub cursor_shape: String,
    pub cursor_blinking: bool,
    pub bell: String,
    pub padding: i32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct ColorConfig {
    pub background: String,
    pub foreground: String,
    pub cursor: String,
    pub selection: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct BehaviorConfig {
    pub confirm_close: bool,
    pub close_last_tab: String,
    pub new_terminal_directory: String,
    pub copy_on_selection: bool,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            theme: "Cybersecurity".into(),
            appearance: AppearanceConfig::default(),
            typography: TypographyConfig::default(),
            terminal: TerminalConfig::default(),
            colors: ColorConfig::default(),
            behavior: BehaviorConfig::default(),
        }
    }
}

impl Default for AppearanceConfig {
    fn default() -> Self {
        Self {
            window_transparency: 100,
            ui_density: "comfortable".into(),
        }
    }
}

impl Default for TypographyConfig {
    fn default() -> Self {
        Self {
            font_family: "Monospace".into(),
            font_size: 11,
            font_weight: 400,
            line_spacing: 1.0,
            character_spacing: 0.0,
        }
    }
}

impl Default for TerminalConfig {
    fn default() -> Self {
        Self {
            default_shell: "/bin/bash".into(),
            startup_directory: dirs::home_dir()
                .unwrap_or_else(|| PathBuf::from("/"))
                .to_string_lossy()
                .into_owned(),
            scrollback_limit: 10_000,
            cursor_shape: "block".into(),
            cursor_blinking: true,
            bell: "none".into(),
            padding: 8,
        }
    }
}

impl Default for ColorConfig {
    fn default() -> Self {
        Self {
            background: "#080d0a".into(),
            foreground: "#d7e5dc".into(),
            cursor: "#00ff9f".into(),
            selection: "#245339".into(),
        }
    }
}

impl Default for BehaviorConfig {
    fn default() -> Self {
        Self {
            confirm_close: true,
            close_last_tab: "replace".into(),
            new_terminal_directory: "home".into(),
            copy_on_selection: false,
        }
    }
}

pub fn config_dir() -> io::Result<PathBuf> {
    let base = dirs::config_dir().ok_or_else(|| {
        io::Error::new(io::ErrorKind::NotFound, "Could not locate the config directory")
    })?;
    Ok(base.join("nexterm"))
}

pub fn config_path() -> io::Result<PathBuf> {
    Ok(config_dir()?.join("config.toml"))
}

pub fn load() -> (AppConfig, Option<String>) {
    let path = match config_path() {
        Ok(path) => path,
        Err(error) => return (AppConfig::default(), Some(error.to_string())),
    };

    match fs::read_to_string(&path) {
        Ok(text) => match toml::from_str::<AppConfig>(&text) {
            Ok(config) => (validate(config), None),
            Err(error) => (
                AppConfig::default(),
                Some(format!("Could not read {}: {error}", path.display())),
            ),
        },
        Err(error) if error.kind() == io::ErrorKind::NotFound => (AppConfig::default(), None),
        Err(error) => (
            AppConfig::default(),
            Some(format!("Could not read {}: {error}", path.display())),
        ),
    }
}

pub fn save(config: &AppConfig) -> io::Result<()> {
    let dir = config_dir()?;
    fs::create_dir_all(&dir)?;
    let path = dir.join("config.toml");
    let text = toml::to_string_pretty(config)
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;

    let temp = dir.join(format!(".config.toml.{}.tmp", std::process::id()));
    if let Err(error) = fs::write(&temp, text) {
        let _ = fs::remove_file(&temp);
        return Err(error);
    }
    match fs::rename(&temp, &path) {
        Ok(()) => Ok(()),
        Err(error) => {
            let _ = fs::remove_file(&temp);
            Err(error)
        }
    }
}

pub fn load_from_path(path: &Path) -> io::Result<AppConfig> {
    let text = fs::read_to_string(path)?;
    let config = toml::from_str::<AppConfig>(&text)
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
    Ok(validate(config))
}

pub fn export_to_path(config: &AppConfig, path: &Path) -> io::Result<()> {
    let text = toml::to_string_pretty(config)
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
    fs::write(path, text)
}

fn validate(mut config: AppConfig) -> AppConfig {
    config.typography.font_size = config.typography.font_size.clamp(6, 72);
    config.typography.font_weight = config.typography.font_weight.clamp(100, 900);
    config.typography.line_spacing = config.typography.line_spacing.clamp(0.5, 2.0);
    config.terminal.scrollback_limit = config.terminal.scrollback_limit.clamp(0, 1_000_000);
    config.terminal.padding = config.terminal.padding.clamp(0, 64);
    config.appearance.window_transparency = config.appearance.window_transparency.clamp(30, 100);
    config
}

pub fn detect_shells() -> Vec<(String, String)> {
    let mut shells = Vec::new();
    for (name, path) in [
        ("Bash", "/bin/bash"),
        ("Zsh", "/bin/zsh"),
        ("Fish", "/usr/bin/fish"),
    ] {
        if Path::new(path).is_file() {
            shells.push((name.into(), path.into()));
        }
    }
    if let Ok(shell) = std::env::var("SHELL") {
        if Path::new(&shell).is_file()
            && !shells.iter().any(|(_, path)| path == &shell)
        {
            shells.push(("User shell".into(), shell));
        }
    }
    shells
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_are_valid() {
        let config = AppConfig::default();
        assert_eq!(validate(config).typography.font_size, 11);
    }

    #[test]
    fn toml_round_trip() {
        let config = AppConfig::default();
        let text = toml::to_string(&config).unwrap();
        let decoded: AppConfig = toml::from_str(&text).unwrap();
        assert_eq!(decoded.theme, "Cybersecurity");
    }

    #[test]
    fn invalid_numeric_values_are_clamped() {
        let mut config = AppConfig::default();
        config.typography.font_size = 999;
        config.terminal.padding = -20;
        let validated = validate(config);
        assert_eq!(validated.typography.font_size, 72);
        assert_eq!(validated.terminal.padding, 0);
    }
}
