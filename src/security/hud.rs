//! Status bar under the terminal.

use gtk4 as gtk;
use gtk4::pango;
use gtk4::prelude::*;
use std::path::Path;

use super::network::{self, Interface};
use super::privilege::Session;

pub fn host_name() -> String {
    std::fs::read_to_string("/proc/sys/kernel/hostname")
        .unwrap_or_default()
        .trim()
        .to_string()
}

pub struct Hud {
    pub widget: gtk::Box,
    alert: gtk::Label,
    identity: gtk::Label,
    directory: gtk::Label,
    process: gtk::Label,
    address: gtk::Label,
    vpn: gtk::Label,
}

/// What the bar shows about the current terminal.
pub struct State<'a> {
    pub session: &'a Session,
    pub directory: Option<&'a Path>,
    pub process: Option<&'a str>,
    pub interfaces: &'a [Interface],
}

fn label() -> gtk::Label {
    gtk::Label::new(None)
}

/// `~` for the home directory keeps the bar short.
fn shorten(path: &Path, home: &Path) -> String {
    match path.strip_prefix(home) {
        Ok(rest) if rest.as_os_str().is_empty() => "~".into(),
        Ok(rest) => format!("~/{}", rest.display()),
        Err(_) => path.display().to_string(),
    }
}

impl Hud {
    pub fn new() -> Self {
        let widget = gtk::Box::new(gtk::Orientation::Horizontal, 14);
        widget.add_css_class("hud");
        let hud = Self {
            widget,
            alert: label(),
            identity: label(),
            directory: label(),
            process: label(),
            address: label(),
            vpn: label(),
        };
        hud.alert.add_css_class("badge");
        hud.directory.set_ellipsize(pango::EllipsizeMode::Start);
        hud.directory.set_hexpand(true);
        hud.directory.set_xalign(0.0);
        hud.process.set_ellipsize(pango::EllipsizeMode::End);
        for child in [
            &hud.alert,
            &hud.identity,
            &hud.directory,
            &hud.process,
            &hud.address,
            &hud.vpn,
        ] {
            hud.widget.append(child);
        }
        let network = gtk::Button::with_label("NET");
        network.add_css_class("flat");
        network.set_tooltip_text(Some("Local network panel"));
        network.set_focus_on_click(false);
        network.set_action_name(Some("win.network-panel"));
        hud.widget.append(&network);
        hud
    }

    pub fn update(&self, state: &State, user: &str, host: &str) {
        let badge = match state.session {
            Session::Ssh(Some(target)) => Some(format!("SSH → {target}")),
            session => session.badge().map(String::from),
        };
        self.alert.set_visible(badge.is_some());
        self.alert.set_text(badge.as_deref().unwrap_or_default());
        self.identity.set_text(&format!("{user}@{host}"));
        let directory = state
            .directory
            .map(|path| shorten(path, &crate::config::home_dir()))
            .unwrap_or_default();
        self.directory.set_text(&directory);
        self.process
            .set_text(&format!("PROC {}", state.process.unwrap_or("idle")));
        let address = network::local_address(state.interfaces)
            .map_or_else(|| "offline".into(), |ip| ip.to_string());
        self.address.set_text(&format!("IP {address}"));
        match network::active_vpn(state.interfaces) {
            Some(name) => {
                self.vpn.set_text(&format!("VPN {name}"));
                self.vpn.add_css_class("secure");
            }
            None => {
                self.vpn.set_text("VPN off");
                self.vpn.remove_css_class("secure");
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn home_is_abbreviated() {
        let home = Path::new("/home/a");
        assert_eq!(shorten(home, home), "~");
        assert_eq!(shorten(Path::new("/home/a/src"), home), "~/src");
        assert_eq!(shorten(Path::new("/home/ab"), home), "/home/ab");
    }
}
