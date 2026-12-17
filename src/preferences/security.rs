//! Switches for the security features.

use gtk4 as gtk;

use super::{Page, column, hint, row, section, toggle};
use crate::config::SecurityConfig;

type Field = fn(&mut SecurityConfig) -> &mut bool;

pub fn build(page: &Page) -> gtk::Box {
    let column = column();
    let mut current = page.context.config.borrow().security.clone();
    let switches: [(&str, &str, &str, Field); 5] = [
        (
            "Awareness",
            "Status bar (HUD)",
            "User, host, directory, running process, local IP and VPN.",
            |s| &mut s.hud,
        ),
        (
            "Awareness",
            "Root and SSH alerts",
            "Red for root, orange for SSH. Only local processes are seen: becoming root on a remote server is not detected.",
            |s| &mut s.privilege_alerts,
        ),
        (
            "Protection",
            "Paste guard",
            "Confirms multi-line or risky pastes. It catches accidents, not every dangerous command.",
            |s| &mut s.paste_guard,
        ),
        (
            "Tools",
            "Local network panel",
            "Interfaces and listening ports of this machine, without scanning.",
            |s| &mut s.network_panel,
        ),
        (
            "Style",
            "Welcome banner",
            "Logo and system sheet at the top of new terminals.",
            |s| &mut s.banner,
        ),
    ];
    let mut group = "";
    for (title, label, description, field) in switches {
        if title != group {
            section(&column, title);
            group = title;
        }
        let page = page.clone();
        let switch = toggle(*field(&mut current), move |value| {
            page.update(|config| *field(&mut config.security) = value);
        });
        row(&column, label, &switch);
        hint(&column, description);
    }
    column
}
