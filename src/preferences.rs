//! Preferences window. Every change is applied and saved immediately.

mod appearance;
mod configuration;
mod shortcut_page;
mod terminal;

use gtk4 as gtk;
use gtk4::prelude::*;
use std::rc::Rc;

use crate::app::Context;

/// What every preferences page needs.
#[derive(Clone)]
pub struct Page {
    pub context: Rc<Context>,
    pub window: gtk::Window,
    status: gtk::Label,
}

impl Page {
    /// Applies a change and shows any problem at the bottom of the window.
    pub fn update(&self, change: impl FnOnce(&mut crate::config::AppConfig)) {
        match self.context.update(change) {
            Ok(()) => self.status.set_text(""),
            Err(error) => self.report(&error),
        }
    }

    pub fn report(&self, message: &str) {
        self.status.remove_css_class("hint");
        self.status.add_css_class("error");
        self.status.set_text(message);
    }

    pub fn inform(&self, message: &str) {
        self.status.remove_css_class("error");
        self.status.add_css_class("hint");
        self.status.set_text(message);
    }
}

pub fn show(parent: &gtk::ApplicationWindow, context: &Rc<Context>) {
    let window = gtk::Window::builder()
        .title("NEXTERM Settings")
        .default_width(500)
        .default_height(460)
        .transient_for(parent)
        .modal(true)
        .destroy_with_parent(true)
        .build();
    let header = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    header.add_css_class("app-header");
    let brand = gtk::Label::new(Some("NEXTERM"));
    brand.add_css_class("brand");
    let brand_handle = gtk::WindowHandle::new();
    brand_handle.set_child(Some(&brand));
    header.append(&brand_handle);
    let subtitle = gtk::Label::new(Some("SETTINGS"));
    subtitle.add_css_class("header-section");
    header.append(&subtitle);
    let drag = gtk::Box::new(gtk::Orientation::Horizontal, 0);
    drag.set_hexpand(true);
    let drag_handle = gtk::WindowHandle::new();
    drag_handle.set_hexpand(true);
    drag_handle.set_child(Some(&drag));
    header.append(&drag_handle);
    let close = gtk::Button::from_icon_name("window-close-symbolic");
    close.add_css_class("flat");
    close.add_css_class("window-close");
    close.set_tooltip_text(Some("Close settings"));
    close.set_focus_on_click(false);
    let close_window = window.clone();
    close.connect_clicked(move |_| close_window.close());
    header.append(&close);
    window.set_titlebar(Some(&header));

    let status = gtk::Label::new(None);
    status.set_wrap(true);
    status.set_xalign(0.0);
    status.set_selectable(true);
    status.set_margin_start(10);
    status.set_margin_end(10);
    status.set_margin_bottom(6);
    let page = Page {
        context: context.clone(),
        window: window.clone(),
        status: status.clone(),
    };

    let notebook = gtk::Notebook::new();
    notebook.add_css_class("preferences-notebook");
    notebook.set_vexpand(true);
    for (title, content) in [
        ("Appearance", appearance::appearance(&page)),
        ("Typography", appearance::typography(&page)),
        ("Terminal", terminal::build(&page)),
        ("Shortcuts", shortcut_page::build(&page)),
        ("Configuration", configuration::build(&page)),
    ] {
        let scrolled = gtk::ScrolledWindow::new();
        scrolled.set_hscrollbar_policy(gtk::PolicyType::Never);
        scrolled.set_child(Some(&content));
        notebook.append_page(&scrolled, Some(&gtk::Label::new(Some(title))));
    }
    let root = gtk::Box::new(gtk::Orientation::Vertical, 4);
    root.append(&notebook);
    root.append(&status);
    window.set_child(Some(&root));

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

/// Rebuilds the window after the whole configuration was replaced.
fn reopen(page: &Page, message: &str) {
    let parent = page
        .window
        .transient_for()
        .and_downcast::<gtk::ApplicationWindow>();
    page.window.close();
    if let Some(parent) = parent {
        show(&parent, &page.context);
        if !message.is_empty() {
            crate::dialogs::notify(Some(&parent), "Configuration", message);
        }
    }
}

fn column() -> gtk::Box {
    let column = gtk::Box::new(gtk::Orientation::Vertical, 5);
    column.set_margin_top(8);
    column.set_margin_bottom(8);
    column.set_margin_start(10);
    column.set_margin_end(10);
    column
}

fn section(column: &gtk::Box, title: &str) {
    let label = gtk::Label::new(Some(title));
    label.add_css_class("section");
    label.set_xalign(0.0);
    column.append(&label);
}

fn row(column: &gtk::Box, text: &str, control: &impl IsA<gtk::Widget>) {
    let row = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    let label = gtk::Label::new(Some(text));
    label.set_xalign(0.0);
    label.set_hexpand(true);
    control.set_valign(gtk::Align::Center);
    row.append(&label);
    row.append(control);
    column.append(&row);
}

fn hint(column: &gtk::Box, text: &str) {
    let label = gtk::Label::new(Some(text));
    label.add_css_class("hint");
    label.set_wrap(true);
    label.set_xalign(0.0);
    column.append(&label);
}

/// A drop-down over `(stored value, shown label)` pairs.
fn choice(
    options: Vec<(String, String)>,
    selected: &str,
    changed: impl Fn(&str) + 'static,
) -> gtk::DropDown {
    let labels: Vec<&str> = options.iter().map(|(_, label)| label.as_str()).collect();
    let dropdown = gtk::DropDown::from_strings(&labels);
    if let Some(index) = options.iter().position(|(value, _)| value == selected) {
        dropdown.set_selected(index as u32);
    }
    dropdown.connect_selected_notify(move |dropdown| {
        if let Some((value, _)) = options.get(dropdown.selected() as usize) {
            changed(value);
        }
    });
    dropdown
}

fn toggle(active: bool, changed: impl Fn(bool) + 'static) -> gtk::Switch {
    let switch = gtk::Switch::new();
    switch.set_active(active);
    switch.connect_active_notify(move |switch| changed(switch.is_active()));
    switch
}

fn number(
    value: f64,
    (min, max): (f64, f64),
    step: f64,
    digits: u32,
    changed: impl Fn(f64) + 'static,
) -> gtk::SpinButton {
    let spin = gtk::SpinButton::with_range(min, max, step);
    spin.set_digits(digits);
    spin.set_value(value);
    spin.connect_value_changed(move |spin| changed(spin.value()));
    spin
}
