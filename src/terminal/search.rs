//! Search bar over the scrollback of the current terminal. VTE highlights the
//! current match by selecting it.

use gtk4 as gtk;
use gtk4::prelude::*;
use gtk4::{gdk, glib};
use std::rc::Rc;
use vte4::prelude::*;

const PCRE2_CASELESS: u32 = 0x0000_0008;
const PCRE2_MULTILINE: u32 = 0x0000_0400;

type Current = Box<dyn Fn() -> Option<vte4::Terminal>>;

pub struct SearchBar {
    pub widget: gtk::Box,
    entry: gtk::Entry,
    case: gtk::ToggleButton,
    status: gtk::Label,
    current: Current,
}

/// The typed text is searched literally, never as a regular expression.
fn pattern(text: &str) -> String {
    glib::Regex::escape_string(text).to_string()
}

fn button(icon: &str, tooltip: &str) -> gtk::Button {
    let button = gtk::Button::from_icon_name(icon);
    button.set_tooltip_text(Some(tooltip));
    button.add_css_class("flat");
    button
}

impl SearchBar {
    pub fn new(current: impl Fn() -> Option<vte4::Terminal> + 'static) -> Rc<Self> {
        let widget = gtk::Box::new(gtk::Orientation::Horizontal, 4);
        widget.add_css_class("search-bar");
        widget.set_visible(false);
        let entry = gtk::Entry::new();
        entry.set_hexpand(true);
        entry.set_placeholder_text(Some("Search terminal output"));
        let status = gtk::Label::new(None);
        status.add_css_class("warning");
        let case = gtk::ToggleButton::with_label("Aa");
        case.set_tooltip_text(Some("Match case"));
        case.add_css_class("flat");
        let previous = button("go-up-symbolic", "Previous match (Shift+Enter)");
        let next = button("go-down-symbolic", "Next match (Enter)");
        let close = button("window-close-symbolic", "Close search (Escape)");
        for child in [
            entry.upcast_ref::<gtk::Widget>(),
            status.upcast_ref(),
            case.upcast_ref(),
            previous.upcast_ref(),
            next.upcast_ref(),
            close.upcast_ref(),
        ] {
            widget.append(child);
        }

        let bar = Rc::new(Self {
            widget,
            entry,
            case,
            status,
            current: Box::new(current),
        });

        // Callbacks hold weak references: the bar owns the widgets that own them.
        let weak = Rc::downgrade(&bar);
        bar.entry.connect_changed(move |_| {
            if let Some(bar) = weak.upgrade() {
                bar.refresh();
            }
        });
        let weak = Rc::downgrade(&bar);
        bar.case.connect_toggled(move |_| {
            if let Some(bar) = weak.upgrade() {
                bar.refresh();
            }
        });
        for (button, forward) in [(&previous, false), (&next, true)] {
            let weak = Rc::downgrade(&bar);
            button.connect_clicked(move |_| {
                if let Some(bar) = weak.upgrade() {
                    bar.find(forward);
                }
            });
        }
        let weak = Rc::downgrade(&bar);
        close.connect_clicked(move |_| {
            if let Some(bar) = weak.upgrade() {
                bar.close();
            }
        });
        let keys = gtk::EventControllerKey::new();
        keys.set_propagation_phase(gtk::PropagationPhase::Capture);
        let weak = Rc::downgrade(&bar);
        keys.connect_key_pressed(move |_, key, _, state| {
            let Some(bar) = weak.upgrade() else {
                return glib::Propagation::Proceed;
            };
            match key {
                gdk::Key::Escape => bar.close(),
                gdk::Key::Return | gdk::Key::KP_Enter => {
                    bar.find(!state.contains(gdk::ModifierType::SHIFT_MASK));
                }
                _ => return glib::Propagation::Proceed,
            }
            glib::Propagation::Stop
        });
        bar.entry.add_controller(keys);
        bar
    }

    pub fn is_open(&self) -> bool {
        self.widget.is_visible()
    }

    pub fn open(&self) {
        self.widget.set_visible(true);
        self.entry.grab_focus();
        self.refresh();
    }

    pub fn close(&self) {
        self.widget.set_visible(false);
        self.status.set_text("");
        if let Some(terminal) = (self.current)() {
            terminal.search_set_regex(None, 0);
            terminal.unselect_all();
            terminal.grab_focus();
        }
    }

    /// Installs the pattern on the current terminal and jumps to the latest match.
    pub fn refresh(&self) {
        let Some(terminal) = (self.current)() else {
            return;
        };
        if !self.is_open() {
            return;
        }
        terminal.unselect_all();
        let text = self.entry.text();
        if text.is_empty() {
            terminal.search_set_regex(None, 0);
            self.status.set_text("");
            return;
        }
        let mut flags = PCRE2_MULTILINE;
        if !self.case.is_active() {
            flags |= PCRE2_CASELESS;
        }
        match vte4::Regex::for_search(&pattern(&text), flags) {
            Ok(regex) => {
                terminal.search_set_regex(Some(&regex), 0);
                terminal.search_set_wrap_around(true);
                self.find(false);
            }
            Err(error) => self.status.set_text(&error.to_string()),
        }
    }

    fn find(&self, forward: bool) {
        let Some(terminal) = (self.current)() else {
            return;
        };
        if self.entry.text().is_empty() {
            return;
        }
        let found = if forward {
            terminal.search_find_next()
        } else {
            terminal.search_find_previous()
        };
        self.status.set_text(if found { "" } else { "No match" });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn typed_text_is_escaped() {
        assert_eq!(pattern("a.b*(c)"), r"a\.b\*\(c\)");
    }
}
