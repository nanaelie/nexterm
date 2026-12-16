//! Import, export and reset.

use gtk4 as gtk;
use gtk4::gio;
use gtk4::prelude::*;

use super::{Page, column, hint, reopen, row, section};
use crate::config::{AppConfig, io};
use crate::dialogs;

fn file_dialog(title: &str) -> gtk::FileDialog {
    let filter = gtk::FileFilter::new();
    filter.set_name(Some("TOML files"));
    filter.add_pattern("*.toml");
    let filters = gio::ListStore::new::<gtk::FileFilter>();
    filters.append(&filter);
    gtk::FileDialog::builder()
        .title(title)
        .modal(true)
        .filters(&filters)
        .build()
}

fn import(page: &Page) {
    let page = page.clone();
    let window = page.window.clone();
    file_dialog("Import configuration").open(Some(&window), gio::Cancellable::NONE, move |file| {
        // An error here only means the chooser was dismissed.
        let Some(path) = file.ok().and_then(|file| file.path()) else {
            return;
        };
        let shell = page.context.config.borrow().terminal.default_shell.clone();
        match io::import_from(&path, &shell) {
            Ok((config, notes)) => match page.context.update(|current| *current = config) {
                Ok(()) => reopen(&page, &notes.join("\n")),
                Err(error) => page.report(&error),
            },
            Err(error) => page.report(&format!("Import refused, nothing was changed.\n{error}")),
        }
    });
}

fn export(page: &Page) {
    let page = page.clone();
    let window = page.window.clone();
    let dialog = file_dialog("Export configuration");
    dialog.set_initial_name(Some("nexterm-config.toml"));
    dialog.save(Some(&window), gio::Cancellable::NONE, move |file| {
        let Some(path) = file.ok().and_then(|file| file.path()) else {
            return;
        };
        match io::export_to(&page.context.config.borrow(), &path) {
            Ok(()) => page.inform(&format!("Exported to {}", path.display())),
            Err(error) => page.report(&format!("Export failed: {error}")),
        }
    });
}

pub fn build(page: &Page) -> gtk::Box {
    let column = column();
    section(&column, "Configuration file");
    if let Ok(path) = io::config_path() {
        hint(&column, &path.to_string_lossy());
    }

    type Run = fn(&Page);
    let actions: [(&str, &str, Run); 3] = [
        ("Export every preference", "Export…", export),
        ("Load preferences from a file", "Import…", import),
        ("Return to the defaults", "Restore defaults", |page| {
            let target = page.clone();
            dialogs::confirm(
                &page.window,
                "Restore the default preferences?",
                "Your colors, shortcuts and terminal settings will be replaced.",
                "Restore",
                move || match target
                    .context
                    .update(|config| *config = AppConfig::default())
                {
                    Ok(()) => reopen(&target, ""),
                    Err(error) => target.report(&error),
                },
            );
        }),
    ];
    for (label, verb, run) in actions {
        let button = gtk::Button::with_label(verb);
        let page = page.clone();
        button.connect_clicked(move |_| run(&page));
        row(&column, label, &button);
    }
    column
}
