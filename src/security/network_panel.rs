//! Side panel listing local interfaces and listening ports, on demand.

use gtk4 as gtk;
use gtk4::prelude::*;

use super::network;

pub struct NetworkPanel {
    pub widget: gtk::Revealer,
    content: gtk::Box,
}

fn line(content: &gtk::Box, text: &str, class: &str) {
    let label = gtk::Label::new(Some(text));
    label.set_xalign(0.0);
    label.set_wrap(true);
    label.set_wrap_mode(gtk::pango::WrapMode::WordChar);
    label.set_selectable(true);
    label.add_css_class(class);
    content.append(&label);
}

impl NetworkPanel {
    pub fn new() -> Self {
        let content = gtk::Box::new(gtk::Orientation::Vertical, 2);
        let scrolled = gtk::ScrolledWindow::new();
        scrolled.set_hscrollbar_policy(gtk::PolicyType::Never);
        scrolled.set_vexpand(true);
        scrolled.set_child(Some(&content));

        let header = gtk::Box::new(gtk::Orientation::Horizontal, 4);
        let title = gtk::Label::new(Some("LOCAL NETWORK"));
        title.add_css_class("section");
        title.set_hexpand(true);
        title.set_xalign(0.0);
        header.append(&title);
        let refresh = gtk::Button::from_icon_name("view-refresh-symbolic");
        refresh.add_css_class("flat");
        refresh.set_tooltip_text(Some("Refresh"));
        header.append(&refresh);
        let close = gtk::Button::from_icon_name("window-close-symbolic");
        close.add_css_class("flat");
        close.set_tooltip_text(Some("Close panel"));
        close.set_action_name(Some("win.network-panel"));
        header.append(&close);

        let panel = gtk::Box::new(gtk::Orientation::Vertical, 4);
        panel.add_css_class("network-panel");
        panel.set_size_request(290, -1);
        panel.append(&header);
        panel.append(&scrolled);

        let widget = gtk::Revealer::new();
        widget.set_transition_type(gtk::RevealerTransitionType::SlideLeft);
        widget.set_child(Some(&panel));
        // Closed means gone: a hidden revealer must not keep any width of its own.
        widget.set_visible(false);
        widget.connect_child_revealed_notify(|revealer| {
            if !revealer.is_child_revealed() && !revealer.reveals_child() {
                revealer.set_visible(false);
            }
        });

        let weak = content.downgrade();
        refresh.connect_clicked(move |_| {
            if let Some(content) = weak.upgrade() {
                fill(&content);
            }
        });
        Self { widget, content }
    }

    pub fn is_open(&self) -> bool {
        self.widget.reveals_child()
    }

    pub fn set_open(&self, open: bool) {
        if open {
            fill(&self.content);
            self.widget.set_visible(true);
        }
        self.widget.set_reveal_child(open);
    }
}

fn fill(content: &gtk::Box) {
    while let Some(child) = content.first_child() {
        content.remove(&child);
    }
    line(content, "INTERFACES", "section");
    for interface in network::interfaces() {
        let state = if interface.up { "up" } else { "down" };
        let kind = if interface.is_vpn() { " · vpn" } else { "" };
        line(
            content,
            &format!("{} [{state}{kind}]", interface.name),
            "mono",
        );
        for address in &interface.addresses {
            line(content, &format!("  {address}"), "hint");
        }
    }

    line(content, "LISTENING PORTS", "section");
    let sockets = network::listening_sockets();
    if sockets.is_empty() {
        line(content, "none", "hint");
    }
    for socket in sockets {
        let owner = socket.process.as_deref().unwrap_or("other user");
        let class = if socket.exposed() { "warning" } else { "mono" };
        line(
            content,
            &format!("{:<4} {:>5}  {owner}", socket.protocol, socket.port),
            class,
        );
        line(content, &format!("  {}", socket.address), "hint");
    }
    line(
        content,
        "Orange: not limited to this machine (a firewall may still block it). Read from the kernel; nothing is scanned.",
        "hint",
    );
}
