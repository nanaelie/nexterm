use gtk4 as gtk;
use gtk::prelude::*;

mod app;
mod config;
mod terminal;
mod themes;

fn main() -> gtk::glib::ExitCode {
    let application = gtk::Application::builder()
        .application_id("io.nexterm.Terminal")
        .build();

    application.connect_activate(app::build);

    application.run()
}
