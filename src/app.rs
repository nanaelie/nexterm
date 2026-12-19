//! Application life cycle and the state shared by every window.

use gtk4 as gtk;
use gtk4::prelude::*;
use gtk4::{gio, glib};
use std::cell::{OnceCell, RefCell};
use std::rc::{Rc, Weak};

use crate::config::{AppConfig, io, sanitize};
use crate::themes::{self, Theme};
use crate::window::TerminalWindow;
use crate::{dialogs, shortcuts};

pub struct Context {
    pub application: gtk::Application,
    pub config: RefCell<AppConfig>,
    pub theme: RefCell<Theme>,
    windows: RefCell<Vec<Weak<TerminalWindow>>>,
}

impl Context {
    /// Changes the configuration, applies it everywhere and saves it.
    pub fn update(&self, change: impl FnOnce(&mut AppConfig)) -> Result<(), String> {
        let mut config = self.config.borrow().clone();
        change(&mut config);
        let problems = sanitize(&mut config);
        if !problems.is_empty() {
            return Err(problems.join("\n"));
        }
        if config == *self.config.borrow() {
            return Ok(());
        }
        self.config.replace(config);
        self.apply();
        io::save(&self.config.borrow())
            .map_err(|error| format!("The change is applied but could not be saved: {error}"))
    }

    /// Like [`Context::update`], reporting failures in a dialog.
    pub fn update_or_report(&self, change: impl FnOnce(&mut AppConfig)) {
        if let Err(error) = self.update(change) {
            let window = self.application.active_window();
            dialogs::notify(window.as_ref(), "Preferences", &error);
        }
    }

    fn apply(&self) {
        let theme = themes::resolve(&self.config.borrow());
        themes::apply(&theme, self.config.borrow().terminal.padding);
        self.theme.replace(theme);
        shortcuts::apply(&self.application, &self.config.borrow().shortcuts);
        for window in self.live_windows() {
            window.apply_preferences();
        }
    }

    fn live_windows(&self) -> Vec<Rc<TerminalWindow>> {
        let mut windows = self.windows.borrow_mut();
        windows.retain(|window| window.strong_count() > 0);
        windows.iter().filter_map(Weak::upgrade).collect()
    }
}

pub fn run() -> glib::ExitCode {
    let application = gtk::Application::builder()
        .application_id("io.nexterm.Terminal")
        .flags(gio::ApplicationFlags::default())
        .build();
    let context: Rc<OnceCell<Rc<Context>>> = Rc::default();
    let warnings: Rc<RefCell<Vec<String>>> = Rc::default();

    let slot = context.clone();
    let pending = warnings.clone();
    application.connect_startup(move |application| {
        let (config, problems) = io::load();
        let theme = themes::resolve(&config);
        pending.borrow_mut().extend(problems);
        pending.borrow_mut().extend(themes::available(&config).1);
        themes::apply(&theme, config.terminal.padding);
        shortcuts::apply(application, &config.shortcuts);
        // `startup` runs once, so the cell is still empty.
        let _ = slot.set(Rc::new(Context {
            application: application.clone(),
            config: RefCell::new(config),
            theme: RefCell::new(theme),
            windows: RefCell::default(),
        }));
    });

    application.connect_activate(move |_| {
        let Some(context) = context.get() else {
            return;
        };
        let window = TerminalWindow::open(context);
        context.windows.borrow_mut().push(Rc::downgrade(&window));
        let problems = warnings.take();
        if !problems.is_empty() {
            dialogs::notify(
                Some(&window.window),
                "Configuration problem",
                &problems.join("\n"),
            );
        }
    });

    application.run()
}
