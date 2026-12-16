use gtk4 as gtk;
use gtk::prelude::*;
use std::sync::atomic::{AtomicUsize, Ordering};

use crate::terminal::emulator;
use crate::themes::cyber;

static TAB_COUNTER: AtomicUsize = AtomicUsize::new(0);

fn add_terminal_tab(notebook: &gtk::Notebook) {
    let terminal = emulator::create();
    let index = TAB_COUNTER.fetch_add(1, Ordering::Relaxed) + 1;

    let label = gtk::Label::new(Some(&format!("Terminal {index}")));

    let close_button = gtk::Button::with_label("×");
    close_button.add_css_class("tab-close");
    close_button.set_tooltip_text(Some("Close terminal"));
    close_button.set_has_frame(false);

    let tab = gtk::Box::new(gtk::Orientation::Horizontal, 10);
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
            if let Some(page) = notebook.page_num(&terminal_ref) {
                notebook.remove_page(Some(page));
            }

            if notebook.n_pages() == 0 {
                add_terminal_tab(&notebook);
            }
        }
    });
}

pub fn build(app: &gtk::Application) {
    cyber::apply();

    let window = gtk::ApplicationWindow::builder()
        .application(app)
        .title("NEXTERM")
        .default_width(1100)
        .default_height(720)
        .build();

    let root = gtk::Box::new(gtk::Orientation::Vertical, 0);

    let header = gtk::HeaderBar::new();
    header.set_show_title_buttons(true);
    header.set_title_widget(None::<&gtk::Widget>);

    let identity = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    identity.set_valign(gtk::Align::Center);

    let brand = gtk::Label::new(Some("NEXTERM"));
    brand.add_css_class("brand");

    let separator = gtk::Label::new(Some("/"));

    let subtitle = gtk::Label::new(Some("TERMINAL"));
    subtitle.add_css_class("subtitle");

    identity.append(&brand);
    identity.append(&separator);
    identity.append(&subtitle);

    header.pack_start(&identity);

    let settings_button = gtk::Button::with_label("⚙");
    settings_button.set_tooltip_text(Some("Settings"));
    settings_button.add_css_class("header-button");

    let new_button = gtk::Button::with_label("+");
    new_button.set_tooltip_text(Some("New terminal"));
    new_button.add_css_class("header-button");

    header.pack_end(&settings_button);
    header.pack_end(&new_button);

    let notebook = gtk::Notebook::new();
    notebook.set_scrollable(true);
    notebook.set_show_border(false);
    notebook.set_hexpand(true);
    notebook.set_vexpand(true);

    add_terminal_tab(&notebook);

    let tabs = notebook.clone();

    new_button.connect_clicked(move |_| {
        add_terminal_tab(&tabs);
    });

    let new_action = gtk::gio::SimpleAction::new("new-tab", None);
    let tabs = notebook.downgrade();

    new_action.connect_activate(move |_, _| {
        if let Some(notebook) = tabs.upgrade() {
            add_terminal_tab(&notebook);
        }
    });

    app.add_action(&new_action);
    app.set_accels_for_action("app.new-tab", &["<Primary><Shift>t"]);

    let close_action = gtk::gio::SimpleAction::new("close-tab", None);
    let tabs = notebook.downgrade();

    close_action.connect_activate(move |_, _| {
        if let Some(notebook) = tabs.upgrade() {
            if let Some(page) = notebook.current_page() {
                notebook.remove_page(Some(page));
            }

            if notebook.n_pages() == 0 {
                add_terminal_tab(&notebook);
            }
        }
    });

    app.add_action(&close_action);
    app.set_accels_for_action("app.close-tab", &["<Primary><Shift>w"]);

    let parent = window.clone();

    settings_button.connect_clicked(move |_| {
        let settings = gtk::Window::builder()
            .title("NEXTERM Settings")
            .default_width(460)
            .default_height(300)
            .transient_for(&parent)
            .modal(true)
            .build();

        let content = gtk::Box::new(gtk::Orientation::Vertical, 16);

        content.set_margin_top(24);
        content.set_margin_bottom(24);
        content.set_margin_start(24);
        content.set_margin_end(24);

        let title = gtk::Label::new(Some("NEXTERM SETTINGS"));
        title.add_css_class("brand");

        let appearance = gtk::Label::new(Some(
            "Appearance\n\nCybersecurity theme\n\nMore customization options coming soon.",
        ));

        let close = gtk::Button::with_label("Close");
        let settings_window = settings.clone();

        close.connect_clicked(move |_| {
            settings_window.close();
        });

        content.append(&title);
        content.append(&appearance);
        content.append(&close);

        settings.set_child(Some(&content));
        settings.present();
    });

    root.append(&notebook);

    window.set_titlebar(Some(&header));
    window.set_child(Some(&root));

    window.present();
}