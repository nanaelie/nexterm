use gtk4 as gtk;
use gtk::prelude::*;

mod app;
mod terminal;
mod themes;
mod ui;

fn main() -> gtk::glib::ExitCode {
    println!("Hello, world!");
    let application = gtk::Application::builder()
        .application_id("io.nexterm.Terminal")
        .build();

    application.connect_activate(app::build);

    application.run()
}
