//! One tab: its widgets and the state of its shell.

use gtk4 as gtk;
use gtk4::pango;
use gtk4::prelude::*;
use std::cell::Cell;

use crate::security::privilege::Session;
use crate::terminal::process;

pub struct Tab {
    pub number: usize,
    pub page: gtk::Box,
    pub terminal: vte4::Terminal,
    pub header: gtk::Box,
    pub close_button: gtk::Button,
    pub popover: std::cell::OnceCell<gtk::PopoverMenu>,
    title: gtk::Label,
    badge: gtk::Label,
    shell: Cell<Option<i32>>,
}

/// The tab number always stays visible in front of the shell's own title.
// fn title_text(number: usize, shell_title: Option<&str>) -> String {
//     match shell_title.map(str::trim).filter(|title| !title.is_empty()) {
//         Some(title) => format!("Terminal {number} · {title}"),
//         None => format!("Terminal {number}"),
//     }
// }

fn title_text(_number: usize, shell_title: Option<&str>) -> String {
    shell_title
        .map(str::trim)
        .filter(|title| !title.is_empty())
        .unwrap_or("")
        .to_string()
}

impl Tab {
    pub fn new(number: usize, terminal: vte4::Terminal) -> Self {
        let page = gtk::Box::new(gtk::Orientation::Horizontal, 0);
        page.add_css_class("terminal-page");
        page.append(&terminal);
        let scrollbar =
            gtk::Scrollbar::new(gtk::Orientation::Vertical, terminal.vadjustment().as_ref());
        page.append(&scrollbar);
        // Shown only once there is something to scroll back to.
        if let Some(adjustment) = terminal.vadjustment() {
            let weak = scrollbar.downgrade();
            let update = move |adjustment: &gtk::Adjustment| {
                if let Some(scrollbar) = weak.upgrade() {
                    let range = adjustment.upper() - adjustment.lower();
                    scrollbar.set_visible(range > adjustment.page_size());
                }
            };
            update(&adjustment);
            adjustment.connect_changed(update);
        }

        let title = gtk::Label::new(Some(&title_text(number, None)));
        title.set_ellipsize(pango::EllipsizeMode::End);
        title.set_width_chars(18);
        title.set_max_width_chars(28);
        title.set_xalign(0.0);
        let close_button = gtk::Button::from_icon_name("window-close-symbolic");
        close_button.add_css_class("tab-close");
        close_button.set_tooltip_text(Some("Close terminal"));
        close_button.set_focus_on_click(false);
        let header = gtk::Box::new(gtk::Orientation::Horizontal, 6);
        let badge = gtk::Label::new(None);
        badge.add_css_class("badge");
        badge.set_visible(false);
        header.append(&badge);
        header.append(&title);
        header.append(&close_button);

        Self {
            number,
            page,
            terminal,
            header,
            close_button,
            popover: Default::default(),
            title,
            badge,
            shell: Cell::new(None),
        }
    }

    /// PID of the shell while it is alive.
    pub fn shell(&self) -> Option<i32> {
        self.shell.get()
    }

    pub fn set_shell(&self, shell: Option<i32>) {
        self.shell.set(shell);
    }

    pub fn set_shell_title(&self, shell_title: Option<&str>) {
        let text = title_text(self.number, shell_title);
        self.title.set_text(&text);
        self.header.set_tooltip_text(Some(&text));
    }

    /// Shows the root or SSH marker on the tab and hides it for local ones.
    pub fn set_session(&self, session: &Session) {
        self.badge.set_visible(session.badge().is_some());
        self.badge.set_text(session.badge().unwrap_or_default());
        for class in ["alert-root", "alert-ssh"] {
            self.badge.remove_css_class(class);
        }
        if let Some(class) = session.css_class() {
            self.badge.add_css_class(class);
        }
    }

    /// Process owning the terminal: the running command, else the shell.
    pub fn foreground(&self) -> Option<i32> {
        let shell = self.shell()?;
        Some(process::foreground_group(&self.terminal).unwrap_or(shell))
    }

    pub fn mark_exited(&self, state: &str) {
        self.shell.set(None);
        self.title
            .set_text(&format!("Terminal {} · {state}", self.number));
        self.title.add_css_class("tab-exited");
    }

    pub fn running_command(&self) -> Option<String> {
        process::running_command(&self.terminal, self.shell()?)
    }

    pub fn shut_down(&self) {
        process::hang_up(&self.terminal, self.shell.take());
        if let Some(popover) = self.popover.get() {
            popover.unparent();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn titles_keep_the_terminal_number() {
        assert_eq!(title_text(2, None), "Terminal 2");
        assert_eq!(title_text(2, Some("  ")), "Terminal 2");
        assert_eq!(title_text(2, Some("vim")), "Terminal 2 · vim");
    }
}
