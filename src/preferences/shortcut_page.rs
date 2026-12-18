//! Shortcut editor: click a shortcut, then press the new keys.

use gtk4 as gtk;
use gtk4::prelude::*;
use gtk4::{gdk, glib};

use super::{Page, column, hint, row};
use crate::shortcuts::normalize;

fn shown(accel: &str) -> String {
    match gtk::accelerator_parse(accel) {
        Some((key, modifiers)) => gtk::accelerator_get_label(key, modifiers).to_string(),
        None => "Disabled".into(),
    }
}

fn is_modifier(key: gdk::Key) -> bool {
    key.name().is_some_and(|name| {
        ["Shift", "Control", "Alt", "Super", "Meta", "ISO_Level"]
            .iter()
            .any(|prefix| name.starts_with(prefix))
    })
}

fn capture_button(page: &Page, action: &'static str, accel: &str) -> gtk::ToggleButton {
    let button = gtk::ToggleButton::with_label(&shown(accel));
    button.set_size_request(150, -1);
    button.connect_toggled({
        let page = page.clone();
        move |button| {
            if button.is_active() {
                button.set_label("Press keys...");
            } else {
                let config = page.context.config.borrow();
                let entries = config.shortcuts.entries();
                if let Some((_, _, accel)) = entries.iter().find(|entry| entry.0 == action) {
                    button.set_label(&shown(accel));
                }
            }
        }
    });

    let keys = gtk::EventControllerKey::new();
    keys.set_propagation_phase(gtk::PropagationPhase::Capture);
    let page = page.clone();
    let weak = button.downgrade();
    keys.connect_key_pressed(move |_, key, _, state| {
        let Some(button) = weak.upgrade().filter(|button| button.is_active()) else {
            return glib::Propagation::Proceed;
        };
        if is_modifier(key) {
            return glib::Propagation::Stop;
        }
        let modifiers = state & gtk::accelerator_get_default_mod_mask();
        let accel = match key {
            gdk::Key::Escape => None,
            gdk::Key::BackSpace => Some(String::new()),
            _ => Some(gtk::accelerator_name(key.to_lower(), modifiers).to_string()),
        };
        if let Some(accel) = accel {
            match normalize(&accel) {
                Err(reason) if !accel.is_empty() => page.report(reason),
                _ => {
                    page.inform("");
                    page.update(|config| config.shortcuts.set(action, accel));
                }
            }
        }
        button.set_active(false);
        glib::Propagation::Stop
    });
    button.add_controller(keys);
    button
}

pub fn build(page: &Page) -> gtk::Box {
    let column = column();
    hint(
        &column,
        "Click a shortcut and press the new keys. Backspace disables it, Escape cancels.",
    );
    let config = page.context.config.borrow().shortcuts.clone();
    for (action, label, accel) in config.entries() {
        row(&column, label, &capture_button(page, action, accel));
    }
    column
}
