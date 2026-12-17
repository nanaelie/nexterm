//! Reading, writing, importing and exporting the TOML configuration.

use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

use super::{AppConfig, detect_shells, migrate, sanitize};

const MAX_FILE_SIZE: u64 = 256 * 1024;
const SECTIONS: [&str; 10] = [
    "theme",
    "custom_theme",
    "typography",
    "terminal",
    "colors",
    "behavior",
    "shortcuts",
    "window",
    "security",
    // Written by earlier versions, ignored.
    "appearance",
];

pub fn config_dir() -> io::Result<PathBuf> {
    dirs::config_dir()
        .map(|base| base.join("nexterm"))
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "no configuration directory"))
}

pub fn config_path() -> io::Result<PathBuf> {
    Ok(config_dir()?.join("config.toml"))
}

/// Loads the user configuration. It never fails: problems come back as warnings.
pub fn load() -> (AppConfig, Vec<String>) {
    match config_path() {
        Ok(path) => load_from(&path),
        Err(error) => (AppConfig::default(), vec![error.to_string()]),
    }
}

fn load_from(path: &Path) -> (AppConfig, Vec<String>) {
    let text = match read_limited(path) {
        Ok(text) => text,
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            return (AppConfig::default(), Vec::new());
        }
        Err(error) => {
            let warning = format!("Could not read {}: {error}", path.display());
            return (AppConfig::default(), vec![keep_backup(path, warning)]);
        }
    };
    match toml::from_str::<AppConfig>(&text) {
        Ok(mut config) => {
            migrate(&mut config);
            let mut warnings = sanitize(&mut config);
            if let Some(first) = warnings.first_mut() {
                *first = keep_backup(path, first.clone());
            }
            (config, warnings)
        }
        Err(error) => {
            let warning = format!("Invalid configuration {}: {error}", path.display());
            (AppConfig::default(), vec![keep_backup(path, warning)])
        }
    }
}

/// Preserves a faulty file before the next automatic save replaces it.
fn keep_backup(path: &Path, warning: String) -> String {
    let backup = path.with_extension("toml.bak");
    match fs::copy(path, &backup) {
        Ok(_) => format!(
            "{warning}\nThe original file was copied to {}",
            backup.display()
        ),
        Err(error) => format!("{warning}\nNo backup could be made: {error}"),
    }
}

fn read_limited(path: &Path) -> io::Result<String> {
    let metadata = fs::metadata(path)?;
    if !metadata.is_file() || metadata.len() > MAX_FILE_SIZE {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "not a regular file, or larger than 256 KiB",
        ));
    }
    fs::read_to_string(path)
}

/// Writes through a private temporary file and renames it over the target.
pub fn write_atomic(path: &Path, contents: &str) -> io::Result<()> {
    static SEQUENCE: AtomicUsize = AtomicUsize::new(0);
    let dir = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    fs::create_dir_all(dir)?;
    let temp = dir.join(format!(
        ".nexterm-{}-{}.tmp",
        std::process::id(),
        SEQUENCE.fetch_add(1, Ordering::Relaxed)
    ));
    let result = OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(&temp)
        .and_then(|mut file| {
            file.write_all(contents.as_bytes())?;
            file.sync_all()
        })
        .and_then(|()| fs::rename(&temp, path));
    if result.is_err() {
        // Best effort: the original error is the one worth reporting.
        let _ = fs::remove_file(&temp);
    }
    result
}

pub fn save(config: &AppConfig) -> io::Result<()> {
    export_to(config, &config_path()?)
}

pub fn export_to(config: &AppConfig, path: &Path) -> io::Result<()> {
    let text = toml::to_string_pretty(config)
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
    write_atomic(path, &text)
}

/// Strictly validates a file chosen by the user. `current_shell` is kept when the
/// imported shell is not a known one, so that a file cannot choose what gets run.
pub fn import_from(path: &Path, current_shell: &str) -> Result<(AppConfig, Vec<String>), String> {
    let text = read_limited(path).map_err(|error| error.to_string())?;
    let table: toml::Table = toml::from_str(&text).map_err(|error| error.to_string())?;
    if table.is_empty() {
        return Err("the file is empty".into());
    }
    if let Some(key) = table.keys().find(|key| !SECTIONS.contains(&key.as_str())) {
        return Err(format!(
            "not a Nexterm configuration (unknown entry {key:?})"
        ));
    }
    let mut config: AppConfig = toml::from_str(&text).map_err(|error| error.to_string())?;
    migrate(&mut config);
    let problems = sanitize(&mut config);
    if !problems.is_empty() {
        return Err(problems.join("\n"));
    }

    let mut notes = Vec::new();
    let shell = &config.terminal.default_shell;
    if shell != current_shell && !detect_shells().contains(shell) && !is_listed_shell(shell) {
        notes.push(format!(
            "The shell {shell} is not listed on this system and was not applied."
        ));
        config.terminal.default_shell = current_shell.into();
    }
    if !Path::new(&config.terminal.startup_directory).is_dir() {
        notes.push(format!(
            "The startup directory {} does not exist here; the home directory will be used.",
            config.terminal.startup_directory
        ));
    }
    Ok((config, notes))
}

fn is_listed_shell(shell: &str) -> bool {
    Path::new(shell).is_file()
        && fs::read_to_string("/etc/shells")
            .is_ok_and(|list| list.lines().any(|line| line.trim() == shell))
}

#[cfg(test)]
mod tests {
    use super::*;

    struct TempDir(PathBuf);

    impl TempDir {
        fn new(name: &str) -> Self {
            let path = std::env::temp_dir().join(format!("nexterm-{name}-{}", std::process::id()));
            fs::create_dir_all(&path).unwrap();
            Self(path)
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn missing_file_gives_defaults() {
        let dir = TempDir::new("missing");
        let (config, warnings) = load_from(&dir.0.join("config.toml"));
        assert_eq!(config, AppConfig::default());
        assert!(warnings.is_empty());
    }

    #[test]
    fn export_then_import_round_trips_without_leftovers() {
        let dir = TempDir::new("round-trip");
        let path = dir.0.join("config.toml");
        let mut config = AppConfig::default();
        config.typography.font_size = 14;
        config.shortcuts.search = "<Control><Shift>s".into();
        config.custom_theme = Some(crate::themes::cybersecurity());
        export_to(&config, &path).unwrap();
        export_to(&config, &path).unwrap();
        let (imported, notes) = import_from(&path, &config.terminal.default_shell).unwrap();
        assert_eq!(imported, config);
        assert!(notes.is_empty());
        assert_eq!(load_from(&path).0, config);
        assert_eq!(fs::read_dir(&dir.0).unwrap().count(), 1);
    }

    #[test]
    fn invalid_imports_are_rejected() {
        let dir = TempDir::new("invalid");
        let path = dir.0.join("import.toml");
        for text in [
            "",
            "not toml = = 1",
            "[package]\nname = \"other\"",
            "[typography]\nfont_size = 500",
            "[typography]\nfont_size = \"big\"",
            "[colors]\ncursor = \"nope\"",
        ] {
            fs::write(&path, text).unwrap();
            assert!(import_from(&path, "/bin/sh").is_err(), "accepted {text:?}");
        }
    }

    #[test]
    fn import_does_not_apply_an_unlisted_shell() {
        let dir = TempDir::new("shell");
        let path = dir.0.join("import.toml");
        fs::write(&path, "[terminal]\ndefault_shell = \"/tmp/evil\"").unwrap();
        let (config, notes) = import_from(&path, "/bin/sh").unwrap();
        assert_eq!(config.terminal.default_shell, "/bin/sh");
        assert_eq!(notes.len(), 1);
    }

    #[test]
    fn corrupt_file_is_backed_up() {
        let dir = TempDir::new("corrupt");
        let path = dir.0.join("config.toml");
        fs::write(&path, "theme = ").unwrap();
        let (config, warnings) = load_from(&path);
        assert_eq!(config, AppConfig::default());
        assert_eq!(warnings.len(), 1);
        let backup = fs::read_to_string(dir.0.join("config.toml.bak")).unwrap();
        assert_eq!(backup, "theme = ");
    }
}
