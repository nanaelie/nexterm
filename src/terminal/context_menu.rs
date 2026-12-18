//! Right-click menu. Entries are window actions, so GTK greys out disabled ones.

use gtk4 as gtk;
use gtk4::gio;
use gtk4::prelude::*;

fn menu_model() -> gio::Menu {
    let menu = gio::Menu::new();
    for section in [
        &[
            ("Copy", "copy"),
            ("Paste", "paste"),
            ("Select all", "select-all"),
        ][..],
        &[("Search...", "search"), ("Clear screen", "clear")],
        &[("New tab", "new-tab"), ("Close tab", "close-tab")],
    ] {
        let items = gio::Menu::new();
        for (label, action) in section {
            items.append(Some(label), Some(&format!("win.{action}")));
        }
        menu.append_section(None, &items);
    }
    menu
}

/// Attaches the menu to `page`; `refresh` updates action states before opening.
/// The caller must unparent the returned popover when the page goes away.
pub fn attach(page: &gtk::Box, refresh: impl Fn() + 'static) -> gtk::PopoverMenu {
    let popover = gtk::PopoverMenu::from_model(Some(&menu_model()));
    popover.set_parent(page);
    popover.set_has_arrow(false);
    popover.set_halign(gtk::Align::Start);

    let gesture = gtk::GestureClick::new();
    gesture.set_button(gtk::gdk::BUTTON_SECONDARY);
    gesture.set_propagation_phase(gtk::PropagationPhase::Capture);
    let weak = popover.downgrade();
    gesture.connect_pressed(move |gesture, _, x, y| {
        if let Some(popover) = weak.upgrade() {
            refresh();
            popover.set_pointing_to(Some(&gtk::gdk::Rectangle::new(x as i32, y as i32, 1, 1)));
            popover.popup();
            gesture.set_state(gtk::EventSequenceState::Claimed);
        }
    });
    page.add_controller(gesture);
    popover
}
