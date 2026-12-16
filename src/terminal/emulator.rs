use gtk4::pango::FontDescription;
use gtk4::prelude::*;
use vte4::prelude::*;
use vte4::Terminal;

pub fn create() -> Terminal {
    let terminal = Terminal::new();

    let foreground = gtk4::gdk::RGBA::parse("#d7e5dc").unwrap();
    let background = gtk4::gdk::RGBA::parse("#080d0a").unwrap();
    let cursor = gtk4::gdk::RGBA::parse("#00ff9f").unwrap();

    let font = FontDescription::from_string("Monospace 11");

    terminal.set_colors(Some(&foreground), Some(&background), &[]);
    terminal.set_color_cursor(Some(&cursor));
    terminal.set_font(Some(&font));
    terminal.set_scrollback_lines(10000);
    terminal.set_hexpand(true);
    terminal.set_vexpand(true);

    let shell = std::env::var("SHELL").unwrap_or_else(|_| "/bin/bash".into());
    let argv = [shell.as_str(), "-l"];

    terminal.spawn_async(
        vte4::PtyFlags::DEFAULT,
        None,
        &argv,
        &[],
        gtk4::glib::SpawnFlags::DEFAULT,
        || {},
        -1,
        None::<&gtk4::gio::Cancellable>,
        |result| {
            if let Err(error) = result {
                eprintln!("NEXTERM: impossible de démarrer le shell: {error}");
            }
        },
    );

    terminal
}