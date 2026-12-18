//! Shell, scrollback and terminal behavior.

use gtk4 as gtk;
use gtk4::gio;
use gtk4::prelude::*;
use std::path::Path;

use super::{Page, choice, column, hint, number, row, section, toggle};
use crate::config::{AppConfig, PADDING_RANGE, SCROLLBACK_RANGE, detect_shells};

fn pairs(values: &[(&str, &str)]) -> Vec<(String, String)> {
    values
        .iter()
        .map(|(value, label)| (value.to_string(), label.to_string()))
        .collect()
}

fn switch_row(
    column: &gtk::Box,
    page: &Page,
    label: &str,
    active: bool,
    change: fn(&mut AppConfig, bool),
) {
    let page = page.clone();
    let switch = toggle(active, move |value| {
        page.update(|config| change(config, value));
    });
    row(column, label, &switch);
}

fn choice_row(
    column: &gtk::Box,
    page: &Page,
    label: &str,
    options: Vec<(String, String)>,
    selected: &str,
    change: fn(&mut AppConfig, String),
) {
    let page = page.clone();
    let dropdown = choice(options, selected, move |value| {
        let value = value.to_string();
        page.update(|config| change(config, value));
    });
    row(column, label, &dropdown);
}

fn directory_row(column: &gtk::Box, page: &Page, current: &str) {
    let entry = gtk::Entry::new();
    entry.set_text(current);
    entry.set_width_chars(22);
    let entry_page = page.clone();
    entry.connect_changed(move |entry| {
        let path = entry.text().to_string();
        // Incomplete paths are not saved while the user is typing.
        if Path::new(&path).is_absolute() && Path::new(&path).is_dir() {
            entry.remove_css_class("error");
            entry_page.inform("");
            entry_page.update(|config| config.terminal.startup_directory = path);
        } else {
            entry.add_css_class("error");
            entry_page.report("The startup directory must be an existing absolute path.");
        }
    });
    let browse = gtk::Button::with_label("Browse...");
    browse.set_tooltip_text(Some("Choose a directory"));
    let window = page.window.clone();
    let target = entry.clone();
    browse.connect_clicked(move |_| {
        let target = target.clone();
        gtk::FileDialog::new().select_folder(
            Some(&window),
            gio::Cancellable::NONE,
            move |result| {
                // An error here only means the chooser was dismissed.
                if let Some(path) = result.ok().and_then(|folder| folder.path()) {
                    target.set_text(&path.to_string_lossy());
                }
            },
        );
    });
    let controls = gtk::Box::new(gtk::Orientation::Horizontal, 4);
    controls.append(&entry);
    controls.append(&browse);
    row(column, "Startup directory", &controls);
}

pub fn build(page: &Page) -> gtk::Box {
    let column = column();
    let config = page.context.config.borrow().clone();
    let terminal = &config.terminal;
    let behavior = &config.behavior;

    section(&column, "New terminals");
    let mut shells = detect_shells();
    if !shells.contains(&terminal.default_shell) {
        shells.push(terminal.default_shell.clone());
    }
    let shells = shells.into_iter().map(|s| (s.clone(), s)).collect();
    choice_row(
        &column,
        page,
        "Shell",
        shells,
        &terminal.default_shell,
        |c, v| {
            c.terminal.default_shell = v;
        },
    );
    switch_row(
        &column,
        page,
        "Login shell",
        terminal.login_shell,
        |c, v| {
            c.terminal.login_shell = v;
        },
    );
    directory_row(&column, page, &terminal.startup_directory);
    choice_row(
        &column,
        page,
        "New tab opens in",
        pairs(&[
            ("configured", "Startup directory"),
            ("current", "Current directory"),
        ]),
        &behavior.new_terminal_directory,
        |c, v| c.behavior.new_terminal_directory = v,
    );
    hint(
        &column,
        "These four settings apply to terminals opened from now on.",
    );

    section(&column, "Display");
    let scroll_page = page.clone();
    let scrollback = number(
        terminal.scrollback_limit as f64,
        (SCROLLBACK_RANGE.0 as f64, SCROLLBACK_RANGE.1 as f64),
        1000.0,
        0,
        move |value| scroll_page.update(|c| c.terminal.scrollback_limit = value as i64),
    );
    row(&column, "Scrollback lines", &scrollback);
    let padding_page = page.clone();
    let padding = number(
        terminal.padding.into(),
        (PADDING_RANGE.0.into(), PADDING_RANGE.1.into()),
        1.0,
        0,
        move |value| padding_page.update(|c| c.terminal.padding = value as i32),
    );
    row(&column, "Padding (px)", &padding);
    choice_row(
        &column,
        page,
        "Cursor shape",
        pairs(&[
            ("block", "Block"),
            ("ibeam", "I-beam"),
            ("underline", "Underline"),
        ]),
        &terminal.cursor_shape,
        |c, v| c.terminal.cursor_shape = v,
    );
    switch_row(
        &column,
        page,
        "Blinking cursor",
        terminal.cursor_blinking,
        |c, v| {
            c.terminal.cursor_blinking = v;
        },
    );
    switch_row(
        &column,
        page,
        "Bold text in bright colors",
        terminal.bold_is_bright,
        |c, v| {
            c.terminal.bold_is_bright = v;
        },
    );
    switch_row(
        &column,
        page,
        "Scroll on new output",
        terminal.scroll_on_output,
        |c, v| {
            c.terminal.scroll_on_output = v;
        },
    );
    switch_row(
        &column,
        page,
        "Audible bell",
        terminal.bell == "audible",
        |c, v| {
            c.terminal.bell = if v { "audible" } else { "none" }.into();
        },
    );

    section(&column, "Behavior");
    switch_row(
        &column,
        page,
        "Copy on selection",
        behavior.copy_on_selection,
        |c, v| {
            c.behavior.copy_on_selection = v;
        },
    );
    switch_row(
        &column,
        page,
        "Confirm closing a running command",
        behavior.confirm_close,
        |c, v| c.behavior.confirm_close = v,
    );
    switch_row(
        &column,
        page,
        "Close tab when the shell exits",
        behavior.close_on_exit,
        |c, v| {
            c.behavior.close_on_exit = v;
        },
    );
    choice_row(
        &column,
        page,
        "After closing the last tab",
        pairs(&[("replace", "Open a new one"), ("close", "Close the window")]),
        &behavior.close_last_tab,
        |c, v| c.behavior.close_last_tab = v,
    );
    column
}
