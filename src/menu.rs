//! The main menu of the header bar and the About dialog.

use gtk4 as gtk;
use gtk4::gio;
use gtk4::prelude::*;

/// Menu sections, from the most frequent actions to leaving the application.
/// GTK shows each action's shortcut next to its label.
const SECTIONS: [&[(&str, &str)]; 5] = [
    &[("New tab", "new-tab"), ("New window", "new-window")],
    &[("Search…", "search"), ("Network panel", "network-panel")],
    &[("Full screen", "fullscreen")],
    &[
        ("Settings", "settings"),
        ("Shortcuts", "shortcuts"),
        ("About Nexterm", "about"),
    ],
    &[("Quit", "quit")],
];

pub fn button() -> gtk::MenuButton {
    let menu = gio::Menu::new();
    for section in SECTIONS {
        let items = gio::Menu::new();
        for (label, action) in section {
            items.append(Some(label), Some(&format!("win.{action}")));
        }
        menu.append_section(None, &items);
    }
    // Not marked as primary menu: that would take F10 away from programs such as htop.
    let button = gtk::MenuButton::new();
    button.set_icon_name("open-menu-symbolic");
    button.set_menu_model(Some(&menu));
    button.set_tooltip_text(Some("Menu"));
    button.add_css_class("flat");
    button.set_valign(gtk::Align::Center);
    button.set_focus_on_click(false);
    button
}

pub fn show_about(parent: &gtk::ApplicationWindow) {
    gtk::AboutDialog::builder()
        .transient_for(parent)
        .modal(true)
        .program_name("Nexterm")
        .logo_icon_name("utilities-terminal")
        .version(env!("CARGO_PKG_VERSION"))
        .comments("A native Linux terminal for developers and security work.\nBuilt with Rust, GTK4 and VTE.")
        .website("https://github.com/nanaelie/nexterm")
        .website_label("Source code")
        .authors(["Nana Elie", "Nexterm contributors"])
        .build()
        .present();
}
