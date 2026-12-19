//! Creation and styling of VTE widgets.

use gtk4::{gdk, gio, glib, pango};
use std::path::Path;
use vte4::prelude::*;

use crate::config::{AppConfig, home_dir, user_shell};
use crate::themes::Theme;

pub fn create(config: &AppConfig, theme: &Theme) -> vte4::Terminal {
    let terminal = vte4::Terminal::new();
    terminal.set_hexpand(true);
    terminal.set_vexpand(true);
    terminal.set_mouse_autohide(true);
    apply_preferences(&terminal, config, theme);
    terminal
}

/// Applies everything that can change on a running terminal.
pub fn apply_preferences(terminal: &vte4::Terminal, config: &AppConfig, theme: &Theme) {
    let foreground = rgba(&theme.terminal_foreground);
    let background = rgba(&theme.terminal_background);
    let palette: Vec<gdk::RGBA> = theme.ansi.iter().map(|color| rgba(color)).collect();
    let palette: Vec<&gdk::RGBA> = palette.iter().collect();
    terminal.set_colors(Some(&foreground), Some(&background), &palette);
    // The window paints the background and its texture behind the terminal. The
    // color above stays opaque because reverse video uses it for the text.
    terminal.set_clear_background(false);
    terminal.set_color_cursor(Some(&rgba(&theme.cursor)));
    terminal.set_color_highlight(Some(&rgba(&theme.selection)));

    let mut font = pango::FontDescription::new();
    font.set_family(&config.typography.font_family);
    font.set_size(i32::from(config.typography.font_size) * pango::SCALE);
    terminal.set_font(Some(&font));
    terminal.set_cell_height_scale(config.typography.line_spacing);

    let preferences = &config.terminal;
    terminal.set_scrollback_lines(preferences.scrollback_limit);
    terminal.set_audible_bell(preferences.bell == "audible");
    terminal.set_scroll_on_output(preferences.scroll_on_output);
    terminal.set_scroll_on_keystroke(true);
    terminal.set_bold_is_bright(preferences.bold_is_bright);
    terminal.set_cursor_blink_mode(if preferences.cursor_blinking {
        vte4::CursorBlinkMode::On
    } else {
        vte4::CursorBlinkMode::Off
    });
    terminal.set_cursor_shape(match preferences.cursor_shape.as_str() {
        "ibeam" => vte4::CursorShape::Ibeam,
        "underline" => vte4::CursorShape::Underline,
        _ => vte4::CursorShape::Block,
    });
}

/// Starts the configured shell. `done` receives the child PID or the error.
pub fn spawn(
    terminal: &vte4::Terminal,
    config: &AppConfig,
    directory: Option<&Path>,
    done: impl FnOnce(Result<glib::Pid, glib::Error>) + 'static,
) {
    let shell = safe_shell(&config.terminal.default_shell);
    if shell != config.terminal.default_shell {
        print_notice(
            terminal,
            &format!(
                "Shell {} is unavailable, using {shell}.",
                config.terminal.default_shell
            ),
        );
    }
    let wanted = directory.unwrap_or_else(|| Path::new(&config.terminal.startup_directory));
    let directory = if wanted.is_dir() {
        wanted.to_path_buf()
    } else {
        print_notice(
            terminal,
            &format!("Directory {} is unavailable.", wanted.display()),
        );
        home_dir()
    };
    let mut argv = vec![shell.as_str()];
    if config.terminal.login_shell {
        argv.push("-l");
    }
    terminal.spawn_async(
        vte4::PtyFlags::DEFAULT,
        directory.to_str(),
        &argv,
        &[],
        glib::SpawnFlags::DEFAULT,
        || {},
        -1,
        None::<&gio::Cancellable>,
        done,
    );
}

/// Writes a NEXTERM message into the terminal output, in the warning color.
pub fn print_notice(terminal: &vte4::Terminal, message: &str) {
    let message = message.replace(|c: char| c.is_control(), " ");
    terminal.feed(format!("\r\n\x1b[33m[nexterm] {message}\x1b[0m\r\n").as_bytes());
}

fn safe_shell(configured: &str) -> String {
    if Path::new(configured).is_file() {
        configured.into()
    } else {
        user_shell()
    }
}

fn rgba(color: &str) -> gdk::RGBA {
    // Colors are validated when loaded; black is only a last resort.
    gdk::RGBA::parse(color).unwrap_or(gdk::RGBA::BLACK)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_shell_falls_back_to_an_existing_one() {
        let shell = safe_shell("/definitely/missing/nexterm-shell");
        assert!(Path::new(&shell).is_file());
    }
}
