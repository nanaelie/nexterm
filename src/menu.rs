//! The main menu of the header bar and the About dialog.

use gtk4 as gtk;
use gtk4::gio;
use gtk4::prelude::*;

/// Menu sections, from the most frequent actions to leaving the application.
/// GTK shows each action's shortcut next to its label.
const SECTIONS: [&[(&str, &str)]; 5] = [
    &[("New tab", "new-tab"), ("New window", "new-window")],
    &[("Search...", "search"), ("Network panel", "network-panel")],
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

const REPOSITORY: &str = "https://github.com/nanaelie/nexterm";
const ISSUES: &str = "https://github.com/nanaelie/nexterm/issues";

/// Draws the Nexterm logo (same shapes as data/io.nexterm.Terminal.svg, 128 x 128 units).
fn logo(size: i32) -> gtk::DrawingArea {
    let area = gtk::DrawingArea::new();
    area.set_content_width(size);
    area.set_content_height(size);
    area.set_halign(gtk::Align::Center);
    area.set_draw_func(move |_, cr, width, height| {
        let scale = f64::from(width.min(height)) / 128.0;
        cr.scale(scale, scale);
        let rounded = |x: f64, y: f64, w: f64, h: f64, r: f64| {
            let pi = std::f64::consts::PI;
            cr.new_sub_path();
            cr.arc(x + w - r, y + r, r, -pi / 2.0, 0.0);
            cr.arc(x + w - r, y + h - r, r, 0.0, pi / 2.0);
            cr.arc(x + r, y + h - r, r, pi / 2.0, pi);
            cr.arc(x + r, y + r, r, pi, 3.0 * pi / 2.0);
            cr.close_path();
        };
        cr.set_source_rgb(0.031, 0.051, 0.039);
        rounded(0.0, 0.0, 128.0, 128.0, 20.0);
        let _ = cr.fill();
        cr.set_source_rgb(0.063, 0.106, 0.078);
        rounded(12.0, 16.0, 104.0, 96.0, 10.0);
        let _ = cr.fill_preserve();
        cr.set_source_rgb(0.141, 0.325, 0.224);
        cr.set_line_width(2.0);
        let _ = cr.stroke();
        cr.set_line_width(8.0);
        cr.set_line_cap(gtk::cairo::LineCap::Round);
        cr.set_line_join(gtk::cairo::LineJoin::Round);
        cr.set_source_rgb(0.0, 1.0, 0.624);
        cr.move_to(34.0, 42.0);
        cr.line_to(52.0, 60.0);
        cr.line_to(34.0, 78.0);
        let _ = cr.stroke();
        cr.set_source_rgb(0.843, 0.898, 0.863);
        cr.move_to(60.0, 80.0);
        cr.line_to(94.0, 80.0);
        let _ = cr.stroke();
    });
    area
}

pub fn show_about(parent: &gtk::ApplicationWindow) {
    let window = gtk::Window::builder()
        .title("About")
        .transient_for(parent)
        .modal(true)
        .destroy_with_parent(true)
        .resizable(false)
        .default_width(480)
        .build();
    window.add_css_class("about-window");

    // Same header as the settings window.
    let header = gtk::CenterBox::new();
    header.add_css_class("app-header");
    let title = gtk::Label::new(Some("About"));
    title.add_css_class("header-title");
    let handle = gtk::WindowHandle::new();
    handle.set_child(Some(&title));
    header.set_center_widget(Some(&handle));
    let close = gtk::Button::from_icon_name("window-close-symbolic");
    close.add_css_class("flat");
    close.add_css_class("window-close");
    close.add_css_class("settings-close");
    close.set_focus_on_click(false);
    let target = window.clone();
    close.connect_clicked(move |_| target.close());
    header.set_end_widget(Some(&close));
    window.set_titlebar(Some(&header));

    let body = gtk::Box::new(gtk::Orientation::Vertical, 6);
    body.add_css_class("preferences-root");
    body.set_margin_bottom(0);
    body.append(&logo(88));
    let name = gtk::Label::new(Some("Nexterm"));
    name.add_css_class("brand");
    name.set_margin_top(10);
    body.append(&name);
    let version = gtk::Label::new(Some(concat!("Version ", env!("CARGO_PKG_VERSION"))));
    version.add_css_class("hint");
    body.append(&version);
    let about = gtk::Label::new(Some(
        "A native Linux terminal for developers and security work.\nBuilt with Rust, GTK4 and VTE.",
    ));
    about.set_justify(gtk::Justification::Center);
    about.set_margin_top(8);
    body.append(&about);
    let site = gtk::Label::new(None);
    site.set_markup(&format!("<a href=\"{REPOSITORY}\">Source code</a>"));
    body.append(&site);

    let credits = gtk::Label::new(None);
    credits.set_markup(&format!(
        "Created by Nana Elie and the Nexterm contributors.\nReport any issue or suggestion to <a href=\"{ISSUES}\">{ISSUES}</a>"
    ));
    credits.add_css_class("hint");
    credits.set_justify(gtk::Justification::Center);
    credits.set_wrap(true);
    credits.set_margin_top(14);
    credits.set_margin_bottom(16);
    credits.set_margin_start(16);
    credits.set_margin_end(16);
    body.append(&credits);
    window.set_child(Some(&body));

    let keys = gtk::EventControllerKey::new();
    let weak = window.downgrade();
    keys.connect_key_pressed(move |_, key, _, _| match weak.upgrade() {
        Some(window) if key == gtk::gdk::Key::Escape => {
            window.close();
            gtk::glib::Propagation::Stop
        }
        _ => gtk::glib::Propagation::Proceed,
    });
    window.add_controller(keys);
    window.present();
}
