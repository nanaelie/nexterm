//! A window: the single top bar with its tabs, the actions and the shutdown.

use gtk4 as gtk;
use gtk4::prelude::*;
use gtk4::{gio, glib};
use std::cell::{OnceCell, RefCell};
use std::rc::Rc;
use vte4::prelude::*;

use crate::app::Context;
use crate::dialogs;
use crate::preferences;
use crate::tabs::Tab;
use crate::terminal::search::SearchBar;
use crate::terminal::{context_menu, emulator, process};

pub struct TerminalWindow {
    pub window: gtk::ApplicationWindow,
    context: Rc<Context>,
    notebook: gtk::Notebook,
    search: OnceCell<Rc<SearchBar>>,
    tabs: RefCell<Vec<Rc<Tab>>>,
}

fn bar_button(icon: &str, tooltip: &str, action: Option<&str>) -> gtk::Button {
    let button = gtk::Button::from_icon_name(icon);
    button.set_tooltip_text(Some(tooltip));
    button.add_css_class("flat");
    button.set_valign(gtk::Align::Center);
    button.set_focus_on_click(false);
    button.set_action_name(action);
    button
}

impl TerminalWindow {
    pub fn open(context: &Rc<Context>) -> Rc<Self> {
        let geometry = context.config.borrow().window.clone();
        let window = gtk::ApplicationWindow::builder()
            .application(&context.application)
            .title("NEXTERM")
            .default_width(geometry.width)
            .default_height(geometry.height)
            .maximized(geometry.maximized)
            .build();
        // A hidden title bar keeps GTK's resize borders while the tab row
        // serves as the only top bar.
        let no_titlebar = gtk::Box::new(gtk::Orientation::Horizontal, 0);
        no_titlebar.set_visible(false);
        window.set_titlebar(Some(&no_titlebar));

        let notebook = gtk::Notebook::new();
        notebook.set_scrollable(true);
        notebook.set_show_border(false);
        notebook.set_vexpand(true);
        //notebook.add_css_class("notebook-style");

        let this = Rc::new(Self {
            window: window.clone(),
            context: context.clone(),
            notebook: notebook.clone(),
            search: OnceCell::new(),
            tabs: RefCell::default(),
        });

        let header = this.build_top_bar();
        let weak = Rc::downgrade(&this);
        let search = SearchBar::new(move || {
            weak.upgrade()
                .and_then(|this| this.current_tab())
                .map(|tab| tab.terminal.clone())
        });
        let root = gtk::Box::new(gtk::Orientation::Vertical, 0);
        root.add_css_class("main-root");
        root.append(&header);
        root.append(&notebook);
        root.append(&search.widget);
        window.set_child(Some(&root));
        // Set exactly once, here.
        let _ = this.search.set(search);

        this.install_actions();
        let weak = Rc::downgrade(&this);
        window.clipboard().connect_changed(move |_| {
            if let Some(this) = weak.upgrade() {
                this.update_paste_action();
            }
        });
        let weak = Rc::downgrade(&this);
        notebook.connect_switch_page(move |_, page, _| {
            let weak = weak.clone();
            let page = page.clone();
            // Deferred: the notebook moves the focus after this signal.
            glib::idle_add_local_once(move || {
                if let Some(this) = weak.upgrade() {
                    this.focus_page(&page);
                }
            });
        });
        // The window keeps the controller alive until it is destroyed.
        let keep = RefCell::new(Some(this.clone()));
        window.connect_destroy(move |_| {
            keep.take();
        });
        let weak = Rc::downgrade(&this);
        window.connect_close_request(move |_| match weak.upgrade() {
            Some(this) => this.on_close_request(),
            None => glib::Propagation::Proceed,
        });

        this.add_tab();
        window.present();
        this
    }

    fn build_top_bar(&self) -> gtk::Box {
        let header = gtk::Box::new(gtk::Orientation::Horizontal, 0);
        header.add_css_class("app-header");

        let title = gtk::Label::new(Some("NEXTERM"));
        title.add_css_class("brand");

        let title_area = gtk::CenterBox::new();
        title_area.set_hexpand(true);
        title_area.set_center_widget(Some(&title));

        let drag_handle = gtk::WindowHandle::new();
        drag_handle.set_hexpand(true);
        drag_handle.set_child(Some(&title_area));
        header.append(&drag_handle);

        let controls = gtk::Box::new(gtk::Orientation::Horizontal, 1);
        controls.add_css_class("header-controls");
        controls.append(&bar_button(
            "list-add-symbolic",
            "New terminal",
            Some("win.new-tab"),
        ));
        controls.append(&bar_button(
            "emblem-system-symbolic",
            "Settings",
            Some("win.settings"),
        ));
        controls.append(&bar_button(
            "window-minimize-symbolic",
            "Minimize",
            Some("window.minimize"),
        ));
        controls.append(&bar_button(
            "window-maximize-symbolic",
            "Maximize",
            Some("window.toggle-maximized"),
        ));
        let close = bar_button(
            "window-close-symbolic",
            "Close window",
            Some("window.close"),
        );
        close.add_css_class("window-close");
        controls.append(&close);
        header.append(&controls);
        header
    }

    fn add_action(self: &Rc<Self>, name: &str, run: impl Fn(&Rc<Self>) + 'static) {
        let action = gio::SimpleAction::new(name, None);
        let weak = Rc::downgrade(self);
        action.connect_activate(move |_, _| {
            if let Some(this) = weak.upgrade() {
                run(&this);
            }
        });
        self.window.add_action(&action);
    }

    fn install_actions(self: &Rc<Self>) {
        self.add_action("new-tab", |this| this.add_tab());
        self.add_action("close-tab", |this| {
            if let Some(tab) = this.current_tab() {
                this.request_close(&tab);
            }
        });
        self.add_action("previous-tab", |this| this.step_tab(-1));
        self.add_action("next-tab", |this| this.step_tab(1));
        self.add_action("copy", |this| {
            if let Some(tab) = this.current_tab() {
                tab.terminal.copy_clipboard_format(vte4::Format::Text);
            }
        });
        self.add_action("paste", |this| {
            if let Some(tab) = this.current_tab() {
                tab.terminal.paste_clipboard();
            }
        });
        self.add_action("select-all", |this| {
            if let Some(tab) = this.current_tab() {
                tab.terminal.select_all();
            }
        });
        self.add_action("clear", |this| {
            if let Some(tab) = this.current_tab()
                && tab.shell().is_some()
                && tab.running_command().is_none()
            {
                tab.terminal.reset(true, true);
                // Ctrl+L makes the idle shell redraw its prompt.
                tab.terminal.feed_child(b"\x0c");
            }
        });
        self.add_action("search", |this| {
            if let Some(search) = this.search.get() {
                search.open();
            }
        });
        self.add_action("settings", |this| {
            preferences::show(&this.window, &this.context);
        });
        self.add_action("fullscreen", |this| {
            if this.window.is_fullscreen() {
                this.window.unfullscreen();
            } else {
                this.window.fullscreen();
            }
        });
        self.add_action("font-increase", |this| this.zoom(Some(1)));
        self.add_action("font-decrease", |this| this.zoom(Some(-1)));
        self.add_action("font-reset", |this| this.zoom(None));
    }

    fn zoom(&self, step: Option<i32>) {
        self.context.update_or_report(|config| {
            let size = &mut config.typography.font_size;
            let (min, max) = crate::config::FONT_SIZE_RANGE;
            *size = match step {
                Some(step) => (i32::from(*size) + step).clamp(min.into(), max.into()) as u16,
                None => crate::config::TypographyConfig::default().font_size,
            };
        });
    }

    fn current_tab(&self) -> Option<Rc<Tab>> {
        let page = self.notebook.nth_page(self.notebook.current_page())?;
        self.tabs
            .borrow()
            .iter()
            .find(|tab| tab.page.upcast_ref::<gtk::Widget>() == &page)
            .cloned()
    }

    fn focus_page(&self, page: &gtk::Widget) {
        if let Some(tab) = self.current_tab()
            && tab.page.upcast_ref::<gtk::Widget>() == page
        {
            self.update_actions();
            match self.search.get() {
                Some(search) if search.is_open() => search.refresh(),
                _ => {
                    tab.terminal.grab_focus();
                }
            }
        }
    }

    fn step_tab(&self, step: i32) {
        let count = self.notebook.n_pages() as i32;
        if let Some(page) = self.notebook.current_page() {
            let target = (page as i32 + step).rem_euclid(count.max(1));
            self.notebook.set_current_page(Some(target as u32));
        }
    }

    fn set_action_enabled(&self, name: &str, enabled: bool) {
        if let Some(action) = self
            .window
            .lookup_action(name)
            .and_downcast::<gio::SimpleAction>()
        {
            action.set_enabled(enabled);
        }
    }

    /// Greys out the entries that would do nothing right now.
    fn update_actions(&self) {
        let Some(tab) = self.current_tab() else {
            return;
        };
        let alive = tab.shell().is_some();
        self.set_action_enabled("copy", tab.terminal.has_selection());
        self.update_paste_action();
        self.set_action_enabled("clear", alive && tab.running_command().is_none());
    }

    /// Kept current by the clipboard itself, so the shortcut is never stale.
    fn update_paste_action(&self) {
        let formats = self.window.clipboard().formats();
        let has_text = formats.contains_type(glib::Type::STRING)
            || formats.contain_mime_type("text/plain")
            || formats.contain_mime_type("text/plain;charset=utf-8");
        self.set_action_enabled("paste", has_text);
    }

    pub fn add_tab(self: &Rc<Self>) {
        let config = self.context.config.borrow().clone();
        let tabs = self.tabs.borrow();
        let mut number = tabs.len() + 1;
        while tabs.iter().any(|tab| tab.number == number) {
            number += 1;
        }
        drop(tabs);
        let directory = (config.behavior.new_terminal_directory == "current")
            .then(|| self.current_tab())
            .flatten()
            .and_then(|tab| tab.shell())
            .and_then(process::working_directory);
        let terminal = emulator::create(&config, &self.context.theme.borrow());
        let tab = Rc::new(Tab::new(number, terminal.clone()));
        self.tabs.borrow_mut().push(tab.clone());
        self.connect_tab(&tab);

        let page = self.notebook.append_page(&tab.page, Some(&tab.header));
        self.notebook.set_tab_reorderable(&tab.page, true);
        self.notebook.set_show_tabs(self.notebook.n_pages() > 1);
        self.notebook.set_current_page(Some(page));

        let weak = Rc::downgrade(&tab);
        emulator::spawn(&terminal, &config, directory.as_deref(), move |result| {
            match (result, weak.upgrade()) {
                (Ok(pid), Some(tab)) => tab.set_shell(Some(pid.0)),
                // The tab was closed before the shell had started.
                (Ok(pid), None) => process::hang_up_pid(pid.0),
                (Err(error), Some(tab)) => {
                    emulator::print_notice(
                        &tab.terminal,
                        &format!("Could not start the shell: {error}"),
                    );
                    tab.mark_exited("failed");
                }
                (Err(error), None) => eprintln!("NEXTERM: could not start the shell: {error}"),
            }
        });
        terminal.grab_focus();
    }

    fn connect_tab(self: &Rc<Self>, tab: &Rc<Tab>) {
        let weak_window = Rc::downgrade(self);
        let weak_tab = Rc::downgrade(tab);
        tab.close_button.connect_clicked(move |_| {
            if let (Some(this), Some(tab)) = (weak_window.upgrade(), weak_tab.upgrade()) {
                this.request_close(&tab);
            }
        });

        let weak_window = Rc::downgrade(self);
        let popover = context_menu::attach(&tab.page, move || {
            if let Some(this) = weak_window.upgrade() {
                this.update_actions();
            }
        });
        // Freshly created tab: the cell is empty.
        let _ = tab.popover.set(popover);

        let weak_tab = Rc::downgrade(tab);
        tab.terminal.connect_window_title_changed(move |terminal| {
            if let Some(tab) = weak_tab.upgrade()
                && tab.shell().is_some()
            {
                tab.set_shell_title(terminal.window_title().as_deref());
            }
        });

        let weak_window = Rc::downgrade(self);
        tab.terminal.connect_selection_changed(move |terminal| {
            let Some(this) = weak_window.upgrade() else {
                return;
            };
            this.set_action_enabled("copy", terminal.has_selection());
            // Search matches are selections too and must not reach the clipboard.
            let searching = this.search.get().is_some_and(|search| search.is_open());
            if terminal.has_selection()
                && !searching
                && this.context.config.borrow().behavior.copy_on_selection
            {
                terminal.copy_clipboard_format(vte4::Format::Text);
            }
        });

        let weak_window = Rc::downgrade(self);
        let weak_tab = Rc::downgrade(tab);
        tab.terminal.connect_child_exited(move |terminal, status| {
            let (Some(this), Some(tab)) = (weak_window.upgrade(), weak_tab.upgrade()) else {
                return;
            };
            tab.mark_exited("exited");
            if this.context.config.borrow().behavior.close_on_exit {
                this.remove_tab(&tab);
            } else {
                emulator::print_notice(
                    terminal,
                    &format!(
                        "Shell exited with {}. Close the tab when done.",
                        process::describe_exit(status)
                    ),
                );
            }
        });
    }

    fn request_close(self: &Rc<Self>, tab: &Rc<Tab>) {
        let confirm = self.context.config.borrow().behavior.confirm_close;
        match tab.running_command().filter(|_| confirm) {
            Some(command) => {
                let weak_window = Rc::downgrade(self);
                let weak_tab = Rc::downgrade(tab);
                dialogs::confirm(
                    &self.window,
                    &format!("Close Terminal {}?", tab.number),
                    &format!("\"{command}\" is still running and will be terminated."),
                    "Close terminal",
                    move || {
                        if let (Some(this), Some(tab)) = (weak_window.upgrade(), weak_tab.upgrade())
                        {
                            this.remove_tab(&tab);
                        }
                    },
                );
            }
            None => self.remove_tab(tab),
        }
    }

    fn remove_tab(self: &Rc<Self>, tab: &Rc<Tab>) {
        let Some(page) = self.notebook.page_num(&tab.page) else {
            return;
        };
        tab.shut_down();
        self.tabs
            .borrow_mut()
            .retain(|other| !Rc::ptr_eq(other, tab));
        self.notebook.remove_page(Some(page));
        self.notebook.set_show_tabs(self.notebook.n_pages() > 1);
        if self.notebook.n_pages() == 0 {
            if self.context.config.borrow().behavior.close_last_tab == "close" {
                self.window.close();
            } else {
                self.add_tab();
            }
        }
    }

    pub fn apply_preferences(&self) {
        let config = self.context.config.borrow();
        let theme = self.context.theme.borrow();
        for tab in self.tabs.borrow().iter() {
            emulator::apply_preferences(&tab.terminal, &config, &theme);
        }
    }

    fn on_close_request(self: &Rc<Self>) -> glib::Propagation {
        let running = self
            .tabs
            .borrow()
            .iter()
            .filter(|tab| tab.running_command().is_some())
            .count();
        if running > 0 && self.context.config.borrow().behavior.confirm_close {
            let weak = Rc::downgrade(self);
            dialogs::confirm(
                &self.window,
                "Close this window?",
                &format!("Commands are still running in {running} terminal(s)."),
                "Close window",
                move || {
                    if let Some(this) = weak.upgrade() {
                        this.shut_down();
                        this.window.destroy();
                    }
                },
            );
            return glib::Propagation::Stop;
        }
        self.shut_down();
        glib::Propagation::Proceed
    }

    fn shut_down(&self) {
        let maximized = self.window.is_maximized();
        let (width, height) = self.window.default_size();
        self.context.update_or_report(|config| {
            config.window.maximized = maximized;
            if !maximized && width > 0 && height > 0 {
                config.window.width = width;
                config.window.height = height;
            }
        });
        for tab in self.tabs.take() {
            tab.shut_down();
        }
    }
}
