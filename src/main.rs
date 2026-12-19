mod app;
mod config;
mod dialogs;
mod menu;
mod preferences;
mod security;
mod shortcuts;
mod tabs;
mod terminal;
mod themes;
mod window;

fn main() -> gtk4::glib::ExitCode {
    app::run()
}
