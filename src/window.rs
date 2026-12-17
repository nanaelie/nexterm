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
use crate::security::hud::{self, Hud};
use crate::security::network_panel::NetworkPanel;
use crate::security::privilege::{self, Session};
use crate::security::{banner, network, paste_guard};
use crate::tabs::Tab;
use crate::terminal::search::SearchBar;
use crate::terminal::{context_menu, emulator, process};

pub struct TerminalWindow {
    pub window: gtk::ApplicationWindow,
    context: Rc<Context>,
    notebook: gtk::Notebook,
    search: OnceCell<Rc<SearchBar>>,
    tabs: RefCell<Vec<Rc<Tab>>>,
    root: gtk::Box,
    hud: Hud,
    network_panel: NetworkPanel,
    /// Latest selection, kept so that a middle click can be checked at once.
    primary: RefCell<String>,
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
            .title("Nexterm")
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

        let root = gtk::Box::new(gtk::Orientation::Vertical, 0);
        root.add_css_class("main-root");
        let this = Rc::new(Self {
            window: window.clone(),
            context: context.clone(),
            notebook: notebook.clone(),
            search: OnceCell::new(),
            tabs: RefCell::default(),
            root: root.clone(),
            hud: Hud::new(),
            network_panel: NetworkPanel::new(),
            primary: RefCell::default(),
        });

        let header = this.build_top_bar();
        let weak = Rc::downgrade(&this);
        let search = SearchBar::new(move || {
            weak.upgrade()
                .and_then(|this| this.current_tab())
                .map(|tab| tab.terminal.clone())
        });
        root.append(&header);
        let middle = gtk::Box::new(gtk::Orientation::Horizontal, 0);
        notebook.set_hexpand(true);
        middle.append(&notebook);
        middle.append(&this.network_panel.widget);
        root.append(&middle);
        root.append(&search.widget);
        root.append(&this.hud.widget);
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

        this.watch_primary_selection();
        this.add_tab();
        this.start_monitor();
        window.present();
        this
    }

    fn build_top_bar(&self) -> gtk::WindowHandle {
        let title = gtk::Label::new(Some("Nexterm"));
        title.add_css_class("brand");

        let controls = gtk::Box::new(gtk::Orientation::Horizontal, 1);
        controls.add_css_class("header-controls");
        controls.append(&bar_button(
            "list-add-symbolic",
            "New terminal",
            Some("win.new-tab"),
        ));
        let menu_button = gtk::MenuButton::new();
        menu_button.set_icon_name("open-menu-symbolic");
        menu_button.set_tooltip_text(Some("Main menu"));
        menu_button.add_css_class("flat");
        menu_button.set_valign(gtk::Align::Center);
        menu_button.set_focus_on_click(false);
        let menu = gtk::Box::new(gtk::Orientation::Vertical, 2);
        menu.set_margin_top(6);
        menu.set_margin_bottom(6);
        menu.set_margin_start(6);
        menu.set_margin_end(6);
        for (label, shortcut, action) in [
            ("Full screen", "F11", "win.fullscreen"),
            ("Shortcuts", "", "win.shortcuts"),
            ("Settings", "", "win.settings"),
            ("About", "", "win.about"),
        ] {
            let item = gtk::Button::new();
            item.add_css_class("flat");
            item.set_halign(gtk::Align::Fill);
            item.set_action_name(Some(action));
            let row = gtk::Box::new(gtk::Orientation::Horizontal, 18);
            let text = gtk::Label::new(Some(label));
            text.set_xalign(0.0);
            text.set_hexpand(true);
            row.append(&text);
            if !shortcut.is_empty() {
                let key = gtk::Label::new(Some(shortcut));
                key.add_css_class("hint");
                row.append(&key);
            }
            item.set_child(Some(&row));
            menu.append(&item);
        }
        let popover = gtk::Popover::new();
        popover.set_child(Some(&menu));
        menu_button.set_popover(Some(&popover));
        controls.append(&menu_button);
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

        // An empty block as wide as the controls balances them, so that the
        // title sits in the middle of the window.
        let balance = gtk::Box::new(gtk::Orientation::Horizontal, 0);
        let widths = gtk::SizeGroup::new(gtk::SizeGroupMode::Horizontal);
        widths.add_widget(&balance);
        widths.add_widget(&controls);

        let header = gtk::CenterBox::new();
        header.add_css_class("app-header");
        header.set_start_widget(Some(&balance));
        header.set_center_widget(Some(&title));
        header.set_end_widget(Some(&controls));

        let drag_handle = gtk::WindowHandle::new();
        drag_handle.set_child(Some(&header));
        drag_handle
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
        self.add_action("paste", |this| this.paste());
        self.add_action("network-panel", |this| {
            let enabled = this.context.config.borrow().security.network_panel;
            let open = enabled && !this.network_panel.is_open();
            this.network_panel.set_open(open);
            if !open && let Some(tab) = this.current_tab() {
                tab.terminal.grab_focus();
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
        self.add_action("shortcuts", |this| {
            preferences::show_shortcuts(&this.window, &this.context);
        });
        self.add_action("about", |this| {
            gtk::AboutDialog::builder()
                .transient_for(&this.window)
                .modal(true)
                .program_name("Nexterm")
                .version(env!("CARGO_PKG_VERSION"))
                .comments("A terminal emulator with a security-focused workspace.")
                .license_type(gtk::License::MitX11)
                .build()
                .present();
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
            self.refresh_security();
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
                (Err(error), None) => eprintln!("Nexterm: could not start the shell: {error}"),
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

        self.guard_paste_gestures(tab);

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
        self.refresh_security();
        let config = self.context.config.borrow();
        let theme = self.context.theme.borrow();
        for tab in self.tabs.borrow().iter() {
            emulator::apply_preferences(&tab.terminal, &config, &theme);
        }
    }

    /// Polls the kernel once a second for what the terminals are doing.
    fn start_monitor(self: &Rc<Self>) {
        self.refresh_security();
        let weak = Rc::downgrade(self);
        glib::timeout_add_seconds_local(1, move || match weak.upgrade() {
            Some(this) => {
                this.refresh_security();
                glib::ControlFlow::Continue
            }
            None => glib::ControlFlow::Break,
        });
    }

    fn refresh_security(&self) {
        let security = self.context.config.borrow().security.clone();
        let current = self.current_tab();
        let mut session = Session::Local;
        for tab in self.tabs.borrow().iter() {
            let found = match tab.foreground() {
                Some(pid) if security.privilege_alerts => privilege::inspect(pid),
                _ => Session::Local,
            };
            tab.set_session(&found);
            if current.as_ref().is_some_and(|c| Rc::ptr_eq(c, tab)) {
                session = found;
            }
        }
        for class in ["alert-root", "alert-ssh"] {
            self.root.remove_css_class(class);
        }
        if let Some(class) = session.css_class() {
            self.root.add_css_class(class);
        }

        if !security.network_panel && self.network_panel.is_open() {
            self.network_panel.set_open(false);
        }
        self.set_action_enabled("network-panel", security.network_panel);
        self.hud.widget.set_visible(security.hud);
        let Some(tab) = current.filter(|_| security.hud) else {
            return;
        };
        let directory = tab.shell().and_then(process::working_directory);
        let command = tab.running_command();
        let user = glib::user_name().to_string_lossy().into_owned();
        self.hud.update(
            &hud::State {
                session: &session,
                directory: directory.as_deref(),
                process: command.as_deref(),
                interfaces: &network::interfaces(),
            },
            &user,
            &banner::host_name(),
        );
    }

    fn paste(self: &Rc<Self>) {
        let Some(tab) = self.current_tab() else {
            return;
        };
        if !self.context.config.borrow().security.paste_guard {
            tab.terminal.paste_clipboard();
            return;
        }
        let weak_window = Rc::downgrade(self);
        let weak_tab = Rc::downgrade(&tab);
        self.window
            .clipboard()
            .read_text_async(gio::Cancellable::NONE, move |result| {
                if let (Some(this), Some(tab), Ok(Some(text))) =
                    (weak_window.upgrade(), weak_tab.upgrade(), result)
                {
                    this.paste_checked(&tab, text.to_string());
                }
            });
    }

    /// Pastes `text`, after confirmation when the guard finds a reason.
    fn paste_checked(&self, tab: &Rc<Tab>, text: String) {
        let risks = paste_guard::analyze(&text);
        if risks.is_empty() {
            tab.terminal.paste_text(&text);
            return;
        }
        let weak = Rc::downgrade(tab);
        dialogs::confirm(
            &self.window,
            "Check this paste",
            &format!(
                "• {}\n\n{}",
                risks.join("\n• "),
                paste_guard::preview(&text)
            ),
            "Paste anyway",
            move || {
                if let Some(tab) = weak.upgrade() {
                    tab.terminal.paste_text(&text);
                    tab.terminal.grab_focus();
                }
            },
        );
    }

    fn watch_primary_selection(self: &Rc<Self>) {
        let weak = Rc::downgrade(self);
        self.window
            .primary_clipboard()
            .connect_changed(move |clipboard| {
                let Some(this) = weak.upgrade() else {
                    return;
                };
                this.primary.borrow_mut().clear();
                let weak = Rc::downgrade(&this);
                clipboard.read_text_async(gio::Cancellable::NONE, move |result| {
                    if let (Some(this), Ok(Some(text))) = (weak.upgrade(), result) {
                        this.primary.replace(text.to_string());
                    }
                });
            });
    }

    /// VTE pastes on middle click and Shift+Insert by itself. Both are taken
    /// over only when needed, so mouse-aware programs keep their middle button.
    fn guard_paste_gestures(self: &Rc<Self>, tab: &Rc<Tab>) {
        let click = gtk::GestureClick::new();
        click.set_button(gtk::gdk::BUTTON_MIDDLE);
        click.set_propagation_phase(gtk::PropagationPhase::Capture);
        let weak_window = Rc::downgrade(self);
        let weak_tab = Rc::downgrade(tab);
        click.connect_pressed(move |gesture, _, _, _| {
            let (Some(this), Some(tab)) = (weak_window.upgrade(), weak_tab.upgrade()) else {
                return;
            };
            let text = this.primary.borrow().clone();
            if this.context.config.borrow().security.paste_guard
                && !paste_guard::analyze(&text).is_empty()
            {
                gesture.set_state(gtk::EventSequenceState::Claimed);
                this.paste_checked(&tab, text);
            }
        });
        tab.page.add_controller(click);

        let keys = gtk::EventControllerKey::new();
        keys.set_propagation_phase(gtk::PropagationPhase::Capture);
        let weak_window = Rc::downgrade(self);
        keys.connect_key_pressed(move |_, key, _, state| {
            let insert = matches!(key, gtk::gdk::Key::Insert | gtk::gdk::Key::KP_Insert);
            match weak_window.upgrade() {
                Some(this) if insert && state.contains(gtk::gdk::ModifierType::SHIFT_MASK) => {
                    this.paste();
                    glib::Propagation::Stop
                }
                _ => glib::Propagation::Proceed,
            }
        });
        tab.page.add_controller(keys);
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
