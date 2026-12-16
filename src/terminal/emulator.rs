use gtk4::pango::FontDescription;
use gtk4::prelude::*;
use vte4::prelude::*;
use vte4::Terminal;
use std::path::Path;

use crate::config::AppConfig;
use crate::themes::Theme;

pub fn create(config: &AppConfig, theme: &Theme) -> Terminal {
    let terminal = Terminal::new();

    let foreground = parse_rgba(&theme.terminal_foreground, 215.0 / 255.0, 229.0 / 255.0, 220.0 / 255.0);
    let background = parse_rgba(&theme.terminal_background, 8.0 / 255.0, 13.0 / 255.0, 10.0 / 255.0);
    let cursor = parse_rgba(&theme.cursor, 0.0, 1.0, 0.624);
    let selection = parse_rgba(&theme.selection, 36.0 / 255.0, 83.0 / 255.0, 57.0 / 255.0);

    let font = FontDescription::from_string(&format!(
        "{} {}",
        config.typography.font_family, config.typography.font_size
    ));
    let palette: Vec<gtk4::gdk::RGBA> = theme
        .ansi
        .iter()
        .map(|color| gtk4::gdk::RGBA::parse(color).unwrap_or_else(|_| gtk4::gdk::RGBA::new(0.0, 0.0, 0.0, 1.0)))
        .collect();
    let palette_refs: Vec<&gtk4::gdk::RGBA> = palette.iter().collect();

    terminal.set_colors(
        Some(&foreground),
        Some(&background),
        palette_refs.as_slice(),
    );
    terminal.set_color_cursor(Some(&cursor));
    terminal.set_color_highlight(Some(&selection));
    terminal.set_font(Some(&font));
    terminal.set_scrollback_lines(config.terminal.scrollback_limit);
    terminal.set_audible_bell(config.terminal.bell == "audible");
    terminal.set_margin_start(config.terminal.padding);
    terminal.set_margin_end(config.terminal.padding);
    terminal.set_margin_top(config.terminal.padding);
    terminal.set_margin_bottom(config.terminal.padding);
    terminal.set_cursor_blink_mode(if config.terminal.cursor_blinking {
        vte4::CursorBlinkMode::On
    } else {
        vte4::CursorBlinkMode::Off
    });
    terminal.set_cursor_shape(match config.terminal.cursor_shape.as_str() {
        "ibeam" => vte4::CursorShape::Ibeam,
        "underline" => vte4::CursorShape::Underline,
        _ => vte4::CursorShape::Block,
    });
    terminal.set_hexpand(true);
    terminal.set_vexpand(true);

    let shell = safe_shell(&config.terminal.default_shell);
    let argv = [shell.as_str(), "-l"];
    let working_directory = safe_start_directory(&config.terminal.startup_directory);

    terminal.spawn_async(
        vte4::PtyFlags::DEFAULT,
        Some(working_directory.as_str()),
        &argv,
        &[],
        gtk4::glib::SpawnFlags::DEFAULT,
        || {},
        -1,
        None::<&gtk4::gio::Cancellable>,
        |result| {
            if let Err(error) = result {
                eprintln!("NEXTERM: could not start shell: {error}");
            }
        },
    );

    terminal
}

fn safe_shell(configured: &str) -> String {
    if Path::new(configured).is_file() {
        return configured.to_string();
    }
    if let Ok(shell) = std::env::var("SHELL") {
        if Path::new(&shell).is_file() {
            return shell;
        }
    }
    "/bin/bash".to_string()
}

fn safe_start_directory(configured: &str) -> String {
    let path = Path::new(configured);
    if path.is_dir() {
        configured.to_string()
    } else {
        dirs::home_dir()
            .unwrap_or_else(|| "/".into())
            .to_string_lossy()
            .into_owned()
    }
}

pub fn apply_font(terminal: &Terminal, config: &AppConfig) {
    let font = FontDescription::from_string(&format!(
        "{} {}",
        config.typography.font_family, config.typography.font_size
    ));
    terminal.set_font(Some(&font));
}

pub fn adjust_font(terminal: &Terminal, config: &mut AppConfig, delta: i16) {
    let new_size = (config.typography.font_size as i16 + delta).clamp(6, 72);
    config.typography.font_size = new_size as u16;
    apply_font(terminal, config);
}

fn parse_rgba(color: &str, r: f32, g: f32, b: f32) -> gtk4::gdk::RGBA {
    gtk4::gdk::RGBA::parse(color)
        .unwrap_or_else(|_| gtk4::gdk::RGBA::new(r, g, b, 1.0))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_shell_falls_back_to_bash_or_environment() {
        assert!(!safe_shell("/definitely/missing/nexterm-shell").is_empty());
    }

    #[test]
    fn missing_directory_falls_back_to_a_directory() {
        let fallback = safe_start_directory("/definitely/missing/nexterm");
        assert!(Path::new(&fallback).is_dir());
    }
}