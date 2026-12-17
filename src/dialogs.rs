//! Small modal dialogs.

use gtk4 as gtk;
use gtk4::gio;
use gtk4::prelude::*;

pub fn notify(parent: Option<&impl IsA<gtk::Window>>, message: &str, detail: &str) {
    eprintln!("Nexterm: {message}: {detail}");
    gtk::AlertDialog::builder()
        .modal(true)
        .message(message)
        .detail(detail)
        .build()
        .show(parent);
}

/// Runs `accept` only if the user picks `verb`; Escape and Enter cancel.
pub fn confirm(
    parent: &impl IsA<gtk::Window>,
    message: &str,
    detail: &str,
    verb: &str,
    accept: impl FnOnce() + 'static,
) {
    let dialog = gtk::AlertDialog::builder()
        .modal(true)
        .message(message)
        .detail(detail)
        .buttons(["Cancel", verb])
        .cancel_button(0)
        .default_button(0)
        .build();
    dialog.choose(Some(parent), gio::Cancellable::NONE, move |choice| {
        if matches!(choice, Ok(1)) {
            accept();
        }
    });
}
