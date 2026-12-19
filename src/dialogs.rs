use gtk4 as gtk;
use gtk4::prelude::*;
use std::cell::RefCell;
use std::rc::Rc;

pub fn notify(parent: Option<&impl IsA<gtk::Window>>, message: &str, detail: &str) {
    eprintln!("Nexterm: {message}: {detail}");
    let dialog = gtk::Window::builder()
        .title(message)
        .default_width(420)
        .modal(true)
        .resizable(false)
        .decorated(false)
        .build();
    dialog.add_css_class("confirm-dialog-window");
    if let Some(parent) = parent {
        dialog.set_transient_for(Some(parent));
    }

    let content = gtk::Box::new(gtk::Orientation::Vertical, 14);
    content.add_css_class("confirm-dialog");
    content.set_margin_top(22);
    content.set_margin_bottom(18);
    content.set_margin_start(22);
    content.set_margin_end(22);

    let title = gtk::Label::new(Some(message));
    title.add_css_class("confirm-title");
    title.set_wrap(true);
    content.append(&title);

    let description = gtk::Label::new(Some(detail));
    description.add_css_class("confirm-detail");
    description.set_wrap(true);
    content.append(&description);

    let button = gtk::Button::with_label("OK");
    button.add_css_class("confirm-primary");
    button.set_halign(gtk::Align::End);
    let weak = dialog.downgrade();
    button.connect_clicked(move |_| {
        if let Some(dialog) = weak.upgrade() {
            dialog.close();
        }
    });
    content.append(&button);

    dialog.set_child(Some(&content));
    dialog.present();
}

/// Runs `accept` only if the user picks `verb`; Escape and Enter cancel.
pub fn confirm(
    parent: &impl IsA<gtk::Window>,
    message: &str,
    detail: &str,
    verb: &str,
    accept: impl FnOnce() + 'static,
) {
    let dialog = gtk::Window::builder()
        .title(message)
        .transient_for(parent)
        .modal(true)
        .default_width(440)
        .resizable(false)
        .decorated(false)
        .build();
    dialog.add_css_class("confirm-dialog-window");

    let content = gtk::Box::new(gtk::Orientation::Vertical, 16);
    content.add_css_class("confirm-dialog");
    content.set_margin_top(22);
    content.set_margin_bottom(18);
    content.set_margin_start(22);
    content.set_margin_end(22);

    let title = gtk::Label::new(Some(message));
    title.add_css_class("confirm-title");
    title.set_wrap(true);
    content.append(&title);

    let description = gtk::Label::new(Some(detail));
    description.add_css_class("confirm-detail");
    description.set_wrap(true);
    content.append(&description);

    let actions = gtk::Box::new(gtk::Orientation::Horizontal, 10);
    actions.add_css_class("confirm-actions");
    actions.set_homogeneous(true);

    let cancel = gtk::Button::with_label("Cancel");
    cancel.add_css_class("confirm-cancel");
    cancel.set_hexpand(true);
    cancel.set_focus_on_click(false);

    let close = gtk::Button::with_label(verb);
    close.add_css_class("confirm-destructive");
    close.set_hexpand(true);
    close.set_focus_on_click(false);

    let weak = dialog.downgrade();
    cancel.connect_clicked(move |_| {
        if let Some(dialog) = weak.upgrade() {
            dialog.close();
        }
    });

    let weak = dialog.downgrade();
    let accept = Rc::new(RefCell::new(Some(accept)));
    let accept_clone = accept.clone();
    close.connect_clicked(move |_| {
        if let Some(dialog) = weak.upgrade() {
            dialog.close();
        }
        if let Some(accept) = accept_clone.borrow_mut().take() {
            accept();
        }
    });

    actions.append(&cancel);
    actions.append(&close);
    content.append(&actions);
    dialog.set_child(Some(&content));

    let keys = gtk::EventControllerKey::new();
    let weak = dialog.downgrade();
    keys.connect_key_pressed(move |_, key, _, _| {
        if key == gtk::gdk::Key::Escape {
            if let Some(dialog) = weak.upgrade() {
                dialog.close();
            }
            gtk::glib::Propagation::Stop
        } else {
            gtk::glib::Propagation::Proceed
        }
    });
    dialog.add_controller(keys);
    dialog.present();
}
