use gtk4 as gtk;
use gtk::prelude::*;
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::atomic::{AtomicUsize, Ordering};

use vte4::prelude::*;

use crate::config::{AppConfig, detect_shells};
use crate::terminal::emulator;
use crate::themes::{Theme, builtins};

static TAB_COUNTER: AtomicUsize = AtomicUsize::new(0);

#[derive(Clone)]
struct AppState {
    config: Rc<RefCell<AppConfig>>,
    theme: Rc<RefCell<Theme>>,
}

fn add_terminal_tab(
    notebook: &gtk::Notebook,
    state: &AppState,
) {
    let terminal = emulator::create(&state.config.borrow(), &state.theme.borrow());
    let index = TAB_COUNTER.fetch_add(1, Ordering::Relaxed) + 1;

    let label = gtk::Label::new(Some(&format!("Terminal {index}")));
    label.set_ellipsize(gtk::pango::EllipsizeMode::End);
    label.set_visible(true);
    label.set_hexpand(true);
    label.add_css_class("tab-title");

    let close_button = gtk::Button::with_label("×");
    close_button.add_css_class("tab-close");
    close_button.set_tooltip_text(Some("Close terminal"));
    close_button.set_has_frame(false);

    let tab = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    tab.set_valign(gtk::Align::Center);
    tab.append(&label);
    tab.append(&close_button);

    let page = notebook.append_page(&terminal, Some(&tab));
    notebook.set_tab_reorderable(&terminal, true);
    notebook.set_current_page(Some(page));

    let notebook_weak = notebook.downgrade();
    let terminal_ref = terminal.clone();
    close_button.connect_clicked(move |_| {
        if let Some(notebook) = notebook_weak.upgrade() {
            close_terminal_page(&notebook, &terminal_ref, &state_close);
        }
    });

    let notebook_close = notebook.clone();
    let state_close = state.clone();
    terminal.connect_child_exited(move |terminal, _status| {
        terminal.set_sensitive(false);
        if let Some(_page) = notebook_close.page_num(terminal) {
            if let Some(tab_widget) = notebook_close.tab_label(terminal) {
                if let Some(tab) = tab_widget.downcast_ref::<gtk::Box>() {
                    if let Some(first) = tab.first_child().and_then(|child| child.downcast::<gtk::Label>().ok()) {
                        first.set_text("Shell exited");
                    }
                }
            }
        }
    });

    add_terminal_context_menu(&terminal);
}

fn close_terminal_page(notebook: &gtk::Notebook, terminal: &vte4::Terminal, state: &AppState) {
    let _page = match notebook.page_num(terminal) {
        Some(page) => page,
        None => return,
    };

    if state.config.borrow().behavior.confirm_close {
        let dialog = gtk::MessageDialog::builder()
            .text("Close this terminal?")
            .secondary_text("The active shell process will be terminated.")
            .modal(true)
            .buttons(gtk::ButtonsType::YesNo)
            .build();
        dialog.connect_response({
            let notebook = notebook.clone();
            let terminal = terminal.clone();
            let state = state.clone();
            move |dialog, response| {
                dialog.close();
                if response == gtk::ResponseType::Yes {
                    remove_terminal_page(&notebook, &terminal, &state);
                }
            }
        });
        dialog.present();
    } else {
        remove_terminal_page(notebook, terminal, state);
    }
}

fn remove_terminal_page(notebook: &gtk::Notebook, terminal: &vte4::Terminal, state: &AppState) {
    if let Some(page) = notebook.page_num(terminal) {
        notebook.remove_page(Some(page));
    }
    if notebook.n_pages() == 0 {
        match state.config.borrow().behavior.close_last_tab.as_str() {
            "close" => {
                if let Some(window) = notebook.root().and_downcast::<gtk::ApplicationWindow>() {
                    window.close();
                }
            }
            _ => add_terminal_tab(notebook, state),
        }
    }
}

fn current_terminal(notebook: &gtk::Notebook) -> Option<vte4::Terminal> {
    notebook
        .current_page()
        .and_then(|page| notebook.nth_page(Some(page)))
        .and_then(|page| page.downcast::<vte4::Terminal>().ok())
}

fn apply_terminal_preferences(notebook: &gtk::Notebook, state: &AppState) {
    let config = state.config.borrow();
    let theme = state.theme.borrow();
    for index in 0..notebook.n_pages() {
        if let Some(terminal) = notebook.nth_page(Some(index)).and_then(|page| page.downcast::<vte4::Terminal>().ok()) {
            emulator::apply_theme(&terminal, &theme);
            emulator::apply_font(&terminal, &config);
            terminal.set_scrollback_lines(config.terminal.scrollback_limit);
        }
    }
}

fn add_terminal_context_menu(terminal: &vte4::Terminal) {
    let popover = gtk::Popover::new();
    popover.set_parent(terminal);
    popover.set_position(gtk::PositionType::Bottom);

    let menu = gtk::Box::new(gtk::Orientation::Vertical, 4);
    let copy = gtk::Button::with_label("Copy");
    let paste = gtk::Button::with_label("Paste");
    let select_all = gtk::Button::with_label("Select All");
    for button in [&copy, &paste, &select_all] {
        button.set_has_frame(false);
        menu.append(button);
    }
    popover.set_child(Some(&menu));

    let terminal_copy = terminal.clone();
    copy.connect_clicked(move |_| terminal_copy.copy_clipboard_format(vte4::Format::Text));
    let terminal_paste = terminal.clone();
    paste.connect_clicked(move |_| terminal_paste.paste_clipboard());
    let terminal_select = terminal.clone();
    select_all.connect_clicked(move |_| terminal_select.select_all());

    let gesture = gtk::GestureClick::new();
    gesture.set_button(3);
    let popover_ref = popover.clone();
    gesture.connect_pressed(move |gesture, _n, x, y| {
        let rect = gtk::gdk::Rectangle::new(x as i32, y as i32, 1, 1);
        popover_ref.set_pointing_to(Some(&rect));
        popover_ref.popup();
        gesture.set_state(gtk::EventSequenceState::Claimed);
    });
    terminal.add_controller(gesture);
}

fn show_settings(parent: &gtk::ApplicationWindow, state: &AppState, terminals: &gtk::Notebook) {
    let window = gtk::Window::builder()
        .title("NEXTERM Settings")
        .default_width(560)
        .default_height(440)
        .transient_for(parent)
        .modal(true)
        .build();

    let root = gtk::Box::new(gtk::Orientation::Vertical, 6);
    root.set_margin_top(10);
    root.set_margin_bottom(10);
    root.set_margin_start(12);
    root.set_margin_end(12);

    let title = gtk::Label::new(Some("SETTINGS"));
    title.add_css_class("brand");
    title.set_xalign(0.0);
    root.append(&title);

    let notebook = gtk::Notebook::new();
    root.append(&notebook);

    let theme_combo = gtk::ComboBoxText::new();
    let mut available_themes = builtins();
    let (custom_themes, theme_error) = crate::themes::load_custom_themes();
    if let Some(error) = theme_error {
        eprintln!("NEXTERM: {error}");
    }
    available_themes.extend(custom_themes);
    for theme in &available_themes {
        theme_combo.append_text(&theme.name);
    }
    let active_theme = state.theme.borrow().name.clone();
    let active_index = available_themes
        .iter()
        .position(|theme| theme.name == active_theme)
        .unwrap_or(0);
    theme_combo.set_active(Some(active_index as u32));

    let font_combo = gtk::ComboBoxText::new();
    for family in ["Monospace", "DejaVu Sans Mono", "Liberation Mono", "Ubuntu Mono", "Fira Code", "JetBrains Mono", "Cascadia Code"] {
        font_combo.append(Some(family), family);
    }
    font_combo.set_active_id(Some(&state.config.borrow().typography.font_family));

    let size_spin = gtk::SpinButton::with_range(6.0, 72.0, 1.0);
    size_spin.set_value(state.config.borrow().typography.font_size as f64);

    let shell_combo = gtk::ComboBoxText::new();
    let mut shell_index = 0;
    for (index, (name, path)) in detect_shells().into_iter().enumerate() {
        shell_combo.append(Some(&path), &format!("{name} ({path})"));
        if path == state.config.borrow().terminal.default_shell {
            shell_index = index as i32;
        }
    }
    shell_combo.set_active(Some(shell_index as u32));

    let startup_entry = gtk::Entry::new();
    startup_entry.set_text(&state.config.borrow().terminal.startup_directory);

    let scrollback = gtk::SpinButton::with_range(0.0, 1_000_000.0, 1000.0);
    scrollback.set_value(state.config.borrow().terminal.scrollback_limit as f64);

    let confirm_switch = gtk::Switch::new();
    confirm_switch.set_active(state.config.borrow().behavior.confirm_close);
    confirm_switch.set_halign(gtk::Align::Start);

    let appearance = settings_category("Appearance");
    add_setting_row(&appearance, "Theme", &theme_combo);
    let background_color = gtk::Entry::new();
    background_color.set_text(&state.theme.borrow().terminal_background);
    let foreground_color = gtk::Entry::new();
    foreground_color.set_text(&state.theme.borrow().terminal_foreground);
    let cursor_color = gtk::Entry::new();
    cursor_color.set_text(&state.theme.borrow().cursor);
    let selection_color = gtk::Entry::new();
    selection_color.set_text(&state.theme.borrow().selection);
    for entry in [&background_color, &foreground_color, &cursor_color, &selection_color] {
        entry.set_width_chars(10);
        entry.set_max_width_chars(12);
    }
    add_setting_row(&appearance, "Terminal background", &background_color);
    add_setting_row(&appearance, "Terminal foreground", &foreground_color);
    add_setting_row(&appearance, "Cursor", &cursor_color);
    add_setting_row(&appearance, "Selection", &selection_color);

    let export_theme = gtk::Button::with_label("Export Current Theme");
    export_theme.set_tooltip_text(Some("Save a reusable TOML theme in ~/.config/nexterm/themes"));
    add_setting_row(&appearance, "Custom theme", &export_theme);
    let state_export = state.clone();
    export_theme.connect_clicked(move |_| {
        if let Err(error) = crate::themes::save_custom_theme(&state_export.theme.borrow()) {
            eprintln!("NEXTERM: could not export theme: {error}");
        }
    });

    let typography = settings_category("Typography");
    add_setting_row(&typography, "Font family", &font_combo);
    add_setting_row(&typography, "Font size", &size_spin);

    let terminal = settings_category("Terminal");
    add_setting_row(&terminal, "Default shell", &shell_combo);
    add_setting_row(&terminal, "Startup directory", &startup_entry);
    add_setting_row(&terminal, "Scrollback limit", &scrollback);

    let behavior = settings_category("Behavior");
    add_setting_row(&behavior, "Confirm closing tabs", &confirm_switch);

    notebook.append_page(&appearance, Some(&gtk::Label::new(Some("Appearance"))));
    notebook.append_page(&typography, Some(&gtk::Label::new(Some("Typography"))));
    notebook.append_page(&terminal, Some(&gtk::Label::new(Some("Terminal"))));
    notebook.append_page(&behavior, Some(&gtk::Label::new(Some("Behavior"))));

    let configuration = settings_category("Configuration");
    let import_button = gtk::Button::with_label("Import configuration…");
    let export_button = gtk::Button::with_label("Export configuration…");
    add_setting_row(&configuration, "Import", &import_button);
    add_setting_row(&configuration, "Export", &export_button);
    notebook.append_page(&configuration, Some(&gtk::Label::new(Some("Configuration"))));

    let window_import = window.clone();
    let state_import = state.clone();
    let terminals_import = terminals.clone();
    import_button.connect_clicked(move |_| {
        let chooser = gtk::FileChooserNative::new(
            Some("Import NEXTERM configuration"),
            Some(&window_import),
            gtk::FileChooserAction::Open,
            Some("Import"),
            Some("Cancel"),
        );
        let state = state_import.clone();
        let terminals = terminals_import.clone();
        let window = window_import.clone();
        chooser.connect_response(move |chooser, response| {
            if response == gtk::ResponseType::Accept {
                if let Some(path) = chooser.file().and_then(|file| file.path()) {
                    match crate::config::load_from_path(&path) {
                        Ok(config) => {
                            if let Err(error) = crate::config::save(&config) {
                                eprintln!("NEXTERM: could not apply imported configuration: {error}");
                            } else {
                                let mut theme = Theme::by_name(&config.theme).unwrap_or_else(crate::themes::cybersecurity);
                                theme.background = config.colors.background.clone();
                                theme.terminal_background = config.colors.background.clone();
                                theme.foreground = config.colors.foreground.clone();
                                theme.terminal_foreground = config.colors.foreground.clone();
                                theme.cursor = config.colors.cursor.clone();
                                theme.selection = config.colors.selection.clone();
                                theme.apply();
                                state.config.replace(config);
                                state.theme.replace(theme);
                                apply_terminal_preferences(&terminals, &state);
                                window.close();
                            }
                        }
                        Err(error) => eprintln!("NEXTERM: invalid configuration file: {error}"),
                    }
                }
            }
            chooser.destroy();
        });
        chooser.show();
    });

    let window_export = window.clone();
    let state_export = state.clone();
    export_button.connect_clicked(move |_| {
        let chooser = gtk::FileChooserNative::new(
            Some("Export NEXTERM configuration"),
            Some(&window_export),
            gtk::FileChooserAction::Save,
            Some("Export"),
            Some("Cancel"),
        );
        chooser.set_current_name("nexterm-config.toml");
        let state = state_export.clone();
        chooser.connect_response(move |chooser, response| {
            if response == gtk::ResponseType::Accept {
                if let Some(path) = chooser.file().and_then(|file| file.path()) {
                    if let Err(error) = crate::config::export_to_path(&state.config.borrow(), &path) {
                        eprintln!("NEXTERM: could not export configuration: {error}");
                    }
                }
            }
            chooser.destroy();
        });
        chooser.show();
    });

    let footer = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    footer.set_halign(gtk::Align::End);
    let defaults = gtk::Button::with_label("Restore Defaults");
    let save = gtk::Button::with_label("Save");
    save.add_css_class("header-button");
    footer.append(&defaults);
    footer.append(&save);
    root.append(&footer);

    let state_live = state.clone();
    let terminals_live = terminals.clone();
    background_color.connect_changed(move |entry| {
        let value = entry.text().to_string();
        if gtk::gdk::RGBA::parse(&value).is_ok() {
            {
                let mut theme = state_live.theme.borrow_mut();
                theme.background = value.clone();
                theme.terminal_background = value.clone();
            }
            state_live.config.borrow_mut().colors.background = value;
            state_live.theme.borrow().apply();
            apply_terminal_preferences(&terminals_live, &state_live);
            if let Err(error) = crate::config::save(&state_live.config.borrow()) {
                eprintln!("NEXTERM: could not save configuration: {error}");
            }
        }
    });

    let state_live = state.clone();
    let terminals_live = terminals.clone();
    foreground_color.connect_changed(move |entry| {
        let value = entry.text().to_string();
        if gtk::gdk::RGBA::parse(&value).is_ok() {
            {
                let mut theme = state_live.theme.borrow_mut();
                theme.foreground = value.clone();
                theme.terminal_foreground = value.clone();
            }
            state_live.config.borrow_mut().colors.foreground = value;
            state_live.theme.borrow().apply();
            apply_terminal_preferences(&terminals_live, &state_live);
            if let Err(error) = crate::config::save(&state_live.config.borrow()) {
                eprintln!("NEXTERM: could not save configuration: {error}");
            }
        }
    });

    let state_live = state.clone();
    let terminals_live = terminals.clone();
    cursor_color.connect_changed(move |entry| {
        let value = entry.text().to_string();
        if gtk::gdk::RGBA::parse(&value).is_ok() {
            {
                let mut theme = state_live.theme.borrow_mut();
                theme.cursor = value.clone();
            }
            state_live.config.borrow_mut().colors.cursor = value;
            apply_terminal_preferences(&terminals_live, &state_live);
            if let Err(error) = crate::config::save(&state_live.config.borrow()) {
                eprintln!("NEXTERM: could not save configuration: {error}");
            }
        }
    });

    let state_live = state.clone();
    let terminals_live = terminals.clone();
    selection_color.connect_changed(move |entry| {
        let value = entry.text().to_string();
        if gtk::gdk::RGBA::parse(&value).is_ok() {
            {
                let mut theme = state_live.theme.borrow_mut();
                theme.selection = value.clone();
            }
            state_live.config.borrow_mut().colors.selection = value;
            apply_terminal_preferences(&terminals_live, &state_live);
            if let Err(error) = crate::config::save(&state_live.config.borrow()) {
                eprintln!("NEXTERM: could not save configuration: {error}");
            }
        }
    });

    let state_live = state.clone();
    let terminals_live = terminals.clone();
    let background_color_theme = background_color.clone();
    let foreground_color_theme = foreground_color.clone();
    let cursor_color_theme = cursor_color.clone();
    let selection_color_theme = selection_color.clone();
    theme_combo.connect_changed(move |combo| {
        if let Some(name) = combo.active_text() {
            if let Some(theme) = Theme::by_name(name.as_str()) {
                {
                    let mut config = state_live.config.borrow_mut();
                    config.theme = name.to_string();
                    config.colors.background = theme.terminal_background.clone();
                    config.colors.foreground = theme.terminal_foreground.clone();
                    config.colors.cursor = theme.cursor.clone();
                    config.colors.selection = theme.selection.clone();
                }
                state_live.theme.replace(theme.clone());
                background_color_theme.set_text(&theme.terminal_background);
                foreground_color_theme.set_text(&theme.terminal_foreground);
                cursor_color_theme.set_text(&theme.cursor);
                selection_color_theme.set_text(&theme.selection);
                theme.apply();
                apply_terminal_preferences(&terminals_live, &state_live);
                if let Err(error) = crate::config::save(&state_live.config.borrow()) {
                    eprintln!("NEXTERM: could not save configuration: {error}");
                }
            }
        }
    });

    let state_live = state.clone();
    let terminals_live = terminals.clone();
    let font_combo_live = font_combo.clone();
    font_combo.connect_changed(move |_| {
        if let Some(family) = font_combo_live.active_id() {
            state_live.config.borrow_mut().typography.font_family = family.to_string();
            apply_terminal_preferences(&terminals_live, &state_live);
            if let Err(error) = crate::config::save(&state_live.config.borrow()) {
                eprintln!("NEXTERM: could not save configuration: {error}");
            }
        }
    });

    let state_live = state.clone();
    let terminals_live = terminals.clone();
    size_spin.connect_value_changed(move |spin| {
        state_live.config.borrow_mut().typography.font_size = spin.value() as u16;
        apply_terminal_preferences(&terminals_live, &state_live);
        if let Err(error) = crate::config::save(&state_live.config.borrow()) {
            eprintln!("NEXTERM: could not save configuration: {error}");
        }
    });

    let state_live = state.clone();
    let terminals_scrollback = terminals.clone();
    scrollback.connect_value_changed(move |spin| {
        state_live.config.borrow_mut().terminal.scrollback_limit = spin.value() as i64;
        for index in 0..terminals_scrollback.n_pages() {
            if let Some(terminal) = terminals_scrollback.nth_page(Some(index)).and_then(|page| page.downcast::<vte4::Terminal>().ok()) {
                terminal.set_scrollback_lines(spin.value() as i64);
            }
        }
        if let Err(error) = crate::config::save(&state_live.config.borrow()) {
            eprintln!("NEXTERM: could not save configuration: {error}");
        }
    });

    let state_save = state.clone();
    let theme_combo_save = theme_combo.clone();
    let font_combo_save = font_combo.clone();
    let size_spin_save = size_spin.clone();
    let shell_combo_save = shell_combo.clone();
    let startup_entry_save = startup_entry.clone();
    let scrollback_save = scrollback.clone();
    let confirm_switch_save = confirm_switch.clone();
    let window_save = window.clone();
    save.connect_clicked(move |_| {
        let mut config = state_save.config.borrow_mut();
        if let Some(name) = theme_combo_save.active_text() {
            config.theme = name.to_string();
            if let Some(theme) = Theme::by_name(&name.to_string()) {
                state_save.theme.replace(theme.clone());
                theme.apply();
            }
        }
        if let Some(family) = font_combo_save.active_id() { config.typography.font_family = family.to_string(); }
        config.typography.font_size = size_spin_save.value() as u16;
        if let Some(path) = shell_combo_save.active_id() {
            config.terminal.default_shell = path.to_string();
        }
        config.terminal.startup_directory = startup_entry_save.text().to_string();
        config.terminal.scrollback_limit = scrollback_save.value() as i64;
        config.behavior.confirm_close = confirm_switch_save.is_active();
        if let Err(error) = crate::config::save(&config) {
            eprintln!("NEXTERM: could not save configuration: {error}");
            return;
        }
        window_save.close();
    });

    let state_defaults = state.clone();
    let window_defaults = window.clone();
    let terminals_defaults = terminals.clone();
    defaults.connect_clicked(move |_| {
        let config = AppConfig::default();
        if let Err(error) = crate::config::save(&config) {
            eprintln!("NEXTERM: could not restore defaults: {error}");
            return;
        }
        let theme = Theme::by_name(&config.theme).unwrap_or_else(crate::themes::cybersecurity);
        theme.apply();
        state_defaults.config.replace(config);
        state_defaults.theme.replace(theme);
        apply_terminal_preferences(&terminals_defaults, &state_defaults);
        window_defaults.close();
    });

    window.set_child(Some(&root));
    window.present();
}

fn settings_category(name: &str) -> gtk::Box {
    let category = gtk::Box::new(gtk::Orientation::Vertical, 6);
    category.set_margin_top(8);
    category.set_margin_bottom(8);
    category.set_margin_start(8);
    category.set_margin_end(8);
    let label = gtk::Label::new(Some(name));
    label.add_css_class("brand");
    label.set_xalign(0.0);
    category.append(&label);
    category
}

fn add_setting_row(category: &gtk::Box, label_text: &str, control: &impl IsA<gtk::Widget>) {
    let row = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    row.set_hexpand(true);
    let label = gtk::Label::new(Some(label_text));
    label.set_xalign(0.0);
    label.set_hexpand(true);
    row.append(&label);
    row.append(control.upcast_ref());
    category.append(&row);
}

pub fn build(app: &gtk::Application) {
    let (config, error) = crate::config::load();
    if let Some(error) = error {
        eprintln!("NEXTERM: {error}");
    }
    let mut theme = Theme::by_name(&config.theme).unwrap_or_else(crate::themes::cybersecurity);
    theme.background = config.colors.background.clone();
    theme.terminal_background = config.colors.background.clone();
    theme.foreground = config.colors.foreground.clone();
    theme.terminal_foreground = config.colors.foreground.clone();
    theme.cursor = config.colors.cursor.clone();
    theme.selection = config.colors.selection.clone();
    theme.apply();

    let state = AppState {
        config: Rc::new(RefCell::new(config)),
        theme: Rc::new(RefCell::new(theme)),
    };

    let window = gtk::ApplicationWindow::builder()
        .application(app)
        .title("NEXTERM")
        .default_width(1100)
        .default_height(720)
        .build();
    window.set_decorated(true);

    let root = gtk::Box::new(gtk::Orientation::Vertical, 0);
    let header = gtk::HeaderBar::new();
    header.set_show_title_buttons(false);
    header.set_title_widget(None::<&gtk::Widget>);

    let identity = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    identity.set_valign(gtk::Align::Center);
    let brand = gtk::Label::new(Some("NEXTERM"));
    brand.add_css_class("brand");
    identity.append(&brand);
    header.pack_start(&identity);

    let new_button = gtk::Button::with_label("+");
    new_button.set_tooltip_text(Some("New terminal (Ctrl+Shift+T)"));
    new_button.add_css_class("header-button");
    let settings_button = gtk::Button::with_label("⚙");
    settings_button.set_tooltip_text(Some("Settings"));
    settings_button.add_css_class("header-button");
    let minimize = gtk::Button::with_label("−");
    minimize.set_tooltip_text(Some("Minimize"));
    minimize.add_css_class("header-button");
    let maximize = gtk::Button::with_label("□");
    maximize.set_tooltip_text(Some("Maximize"));
    maximize.add_css_class("header-button");
    let close = gtk::Button::with_label("×");
    close.set_tooltip_text(Some("Close"));
    close.add_css_class("header-button");
    header.pack_end(&close);
    header.pack_end(&maximize);
    header.pack_end(&minimize);
    header.pack_end(&settings_button);
    header.pack_end(&new_button);

    let notebook = gtk::Notebook::new();
    notebook.set_scrollable(true);
    notebook.set_show_border(false);
    notebook.set_hexpand(true);
    notebook.set_vexpand(true);

    let search_bar = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    search_bar.add_css_class("search-bar");
    search_bar.set_visible(false);
    let search_entry = gtk::Entry::new();
    search_entry.set_hexpand(true);
    search_entry.set_placeholder_text(Some("Search terminal"));
    let previous = gtk::Button::with_label("Previous");
    let next = gtk::Button::with_label("Next");
    let search_close = gtk::Button::with_label("×");
    search_bar.append(&search_entry);
    search_bar.append(&previous);
    search_bar.append(&next);
    search_bar.append(&search_close);

    add_terminal_tab(&notebook, &state);
    root.append(&search_bar);
    root.append(&notebook);

    let tabs = notebook.clone();
    let state_new = state.clone();
    new_button.connect_clicked(move |_| add_terminal_tab(&tabs, &state_new));

    let app_new = app.clone();
    let new_action = gtk::gio::SimpleAction::new("new-tab", None);
    let tabs = notebook.downgrade();
    let state_new = state.clone();
    new_action.connect_activate(move |_, _| {
        if let Some(notebook) = tabs.upgrade() {
            add_terminal_tab(&notebook, &state_new);
        }
    });
    app_new.add_action(&new_action);
    app_new.set_accels_for_action("app.new-tab", &["<Primary><Shift>t"]);

    let close_action = gtk::gio::SimpleAction::new("close-tab", None);
    let tabs = notebook.downgrade();
    let state_close = state.clone();
    close_action.connect_activate(move |_, _| {
        if let Some(notebook) = tabs.upgrade() {
            if let Some(terminal) = current_terminal(&notebook) {
                close_terminal_page(&notebook, &terminal, &state_close);
            }
        }
    });
    app.add_action(&close_action);
    app.set_accels_for_action("app.close-tab", &["<Primary><Shift>w"]);

    let previous_action = gtk::gio::SimpleAction::new("previous-tab", None);
    let tabs = notebook.downgrade();
    previous_action.connect_activate(move |_, _| {
        if let Some(notebook) = tabs.upgrade() {
            if let Some(page) = notebook.current_page() {
                let target = if page == 0 { notebook.n_pages().saturating_sub(1) } else { page - 1 };
                notebook.set_current_page(Some(target));
            }
        }
    });
    app.add_action(&previous_action);
    app.set_accels_for_action("app.previous-tab", &["<Primary>Page_Up"]);

    let next_action = gtk::gio::SimpleAction::new("next-tab", None);
    let tabs = notebook.downgrade();
    next_action.connect_activate(move |_, _| {
        if let Some(notebook) = tabs.upgrade() {
            if let Some(page) = notebook.current_page() {
                let target = if page + 1 >= notebook.n_pages() { 0 } else { page + 1 };
                notebook.set_current_page(Some(target));
            }
        }
    });
    app.add_action(&next_action);
    app.set_accels_for_action("app.next-tab", &["<Primary>Page_Down"]);

    let copy_action = gtk::gio::SimpleAction::new("copy", None);
    let tabs = notebook.downgrade();
    copy_action.connect_activate(move |_, _| {
        if let Some(notebook) = tabs.upgrade() {
            if let Some(terminal) = current_terminal(&notebook) {
                terminal.copy_clipboard_format(vte4::Format::Text);
            }
        }
    });
    app.add_action(&copy_action);
    app.set_accels_for_action("app.copy", &["<Primary><Shift>c"]);

    let paste_action = gtk::gio::SimpleAction::new("paste", None);
    let tabs = notebook.downgrade();
    paste_action.connect_activate(move |_, _| {
        if let Some(notebook) = tabs.upgrade() {
            if let Some(terminal) = current_terminal(&notebook) {
                terminal.paste_clipboard();
            }
        }
    });
    app.add_action(&paste_action);
    app.set_accels_for_action("app.paste", &["<Primary><Shift>v"]);

    let search_action = gtk::gio::SimpleAction::new("search", None);
    let search_bar_action = search_bar.clone();
    let search_entry_action = search_entry.clone();
    search_action.connect_activate(move |_, _| {
        search_bar_action.set_visible(!search_bar_action.is_visible());
        if search_bar_action.is_visible() {
            search_entry_action.grab_focus();
        }
    });
    app.add_action(&search_action);
    app.set_accels_for_action("app.search", &["<Primary><Shift>f"]);

    let search_entry_search = search_entry.clone();
    let tabs_search = notebook.downgrade();
    search_entry_search.connect_changed(move |entry| {
        if let Some(notebook) = tabs_search.upgrade() {
            if let Some(terminal) = current_terminal(&notebook) {
                if entry.text().is_empty() {
                    terminal.search_set_regex(None, 0);
                } else if let Ok(regex) = vte4::Regex::for_search(entry.text().as_str(), 0) {
                    terminal.search_set_regex(Some(&regex), 0);
                    terminal.search_set_wrap_around(true);
                    terminal.search_find_next();
                }
            }
        }
    });
    let tabs_previous = notebook.downgrade();
    previous.connect_clicked(move |_| {
        if let Some(notebook) = tabs_previous.upgrade() {
            if let Some(terminal) = current_terminal(&notebook) {
                terminal.search_find_previous();
            }
        }
    });
    let tabs_next = notebook.downgrade();
    next.connect_clicked(move |_| {
        if let Some(notebook) = tabs_next.upgrade() {
            if let Some(terminal) = current_terminal(&notebook) {
                terminal.search_find_next();
            }
        }
    });
    let search_bar_close = search_bar.clone();
    let search_entry_close = search_entry.clone();
    search_close.connect_clicked(move |_| {
        search_entry_close.set_text("");
        search_bar_close.set_visible(false);
    });
    let search_key_controller = gtk::EventControllerKey::new();
    let search_bar_escape = search_bar.clone();
    let search_entry_escape = search_entry.clone();
    search_key_controller.connect_key_pressed(move |_, key, _, _| {
        if key == gtk::gdk::Key::Escape {
            search_entry_escape.set_text("");
            search_bar_escape.set_visible(false);
            gtk::glib::Propagation::Stop
        } else {
            gtk::glib::Propagation::Proceed
        }
    });
    search_entry.add_controller(search_key_controller);

    let font_increase = gtk::gio::SimpleAction::new("font-increase", None);
    let tabs_font = notebook.downgrade();
    let state_font = state.clone();
    font_increase.connect_activate(move |_, _| {
        if let Some(notebook) = tabs_font.upgrade() {
            if let Some(terminal) = current_terminal(&notebook) {
                emulator::adjust_font(&terminal, &mut state_font.config.borrow_mut(), 1);
            }
        }
    });
    app.add_action(&font_increase);
    app.set_accels_for_action("app.font-increase", &["<Primary>plus", "<Primary>equal"]);

    let font_decrease = gtk::gio::SimpleAction::new("font-decrease", None);
    let tabs_font = notebook.downgrade();
    let state_font = state.clone();
    font_decrease.connect_activate(move |_, _| {
        if let Some(notebook) = tabs_font.upgrade() {
            if let Some(terminal) = current_terminal(&notebook) {
                emulator::adjust_font(&terminal, &mut state_font.config.borrow_mut(), -1);
            }
        }
    });
    app.add_action(&font_decrease);
    app.set_accels_for_action("app.font-decrease", &["<Primary>minus"]);

    let font_reset = gtk::gio::SimpleAction::new("font-reset", None);
    let tabs_font = notebook.downgrade();
    let state_font = state.clone();
    font_reset.connect_activate(move |_, _| {
        if let Some(notebook) = tabs_font.upgrade() {
            if let Some(terminal) = current_terminal(&notebook) {
                state_font.config.borrow_mut().typography.font_size = 11;
                emulator::apply_font(&terminal, &state_font.config.borrow());
            }
        }
    });
    app.add_action(&font_reset);
    app.set_accels_for_action("app.font-reset", &["<Primary>0"]);

    let fullscreen_action = gtk::gio::SimpleAction::new("fullscreen", None);
    let window_fullscreen = window.downgrade();
    fullscreen_action.connect_activate(move |_, _| {
        if let Some(window) = window_fullscreen.upgrade() {
            if window.is_fullscreen() {
                window.unfullscreen();
            } else {
                window.fullscreen();
            }
        }
    });
    app.add_action(&fullscreen_action);
    app.set_accels_for_action("app.fullscreen", &["F11"]);

    let window_settings = window.clone();
    let state_settings = state.clone();
    let terminals_settings = notebook.clone();
    settings_button.connect_clicked(move |_| show_settings(&window_settings, &state_settings, &terminals_settings));

    let window_minimize = window.clone();
    minimize.connect_clicked(move |_| window_minimize.minimize());
    let window_maximize = window.clone();
    maximize.connect_clicked(move |_| {
        if window_maximize.is_maximized() {
            window_maximize.unmaximize();
        } else {
            window_maximize.maximize();
        }
    });
    let window_close = window.clone();
    close.connect_clicked(move |_| window_close.close());

    window.set_titlebar(Some(&header));
    window.set_child(Some(&root));
    window.present();
}