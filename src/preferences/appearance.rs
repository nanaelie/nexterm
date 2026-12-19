//! Theme, colors and typography.

use gtk4 as gtk;
use gtk4::gdk;
use gtk4::prelude::*;
use std::cell::Cell;
use std::rc::Rc;

use super::{Page, choice, column, hint, number, row, section};
use crate::config::{ColorConfig, FONT_SIZE_RANGE, LINE_SPACING_RANGE};
use crate::themes;

type ColorField = fn(&mut ColorConfig) -> &mut String;

const COLORS: [(&str, ColorField); 4] = [
    ("Background", |colors| &mut colors.background),
    ("Text", |colors| &mut colors.foreground),
    ("Cursor", |colors| &mut colors.cursor),
    ("Selection", |colors| &mut colors.selection),
];

fn hex(color: &gdk::RGBA) -> String {
    let byte = |channel: f32| (channel.clamp(0.0, 1.0) * 255.0).round() as u8;
    format!(
        "#{:02x}{:02x}{:02x}",
        byte(color.red()),
        byte(color.green()),
        byte(color.blue())
    )
}

pub fn appearance(page: &Page) -> gtk::Box {
    let column = column();
    let config = page.context.config.borrow().clone();
    let (available, errors) = themes::available(&config);
    if !errors.is_empty() {
        page.report(&errors.join("\n"));
    }
    // Set while the color buttons are refreshed from a newly chosen theme.
    let syncing = Rc::new(Cell::new(false));

    let buttons: Vec<gtk::ColorDialogButton> = COLORS
        .iter()
        .map(|(label, field)| {
            let dialog = gtk::ColorDialog::builder()
                .title(format!("Terminal {}", label.to_lowercase()))
                .with_alpha(false)
                .build();
            let button = gtk::ColorDialogButton::new(Some(dialog));
            let mut colors = config.colors.clone();
            if let Ok(color) = gdk::RGBA::parse(field(&mut colors).as_str()) {
                button.set_rgba(&color);
            }
            let page = page.clone();
            let syncing = syncing.clone();
            let field = *field;
            button.connect_rgba_notify(move |button| {
                if !syncing.get() {
                    let value = hex(&button.rgba());
                    page.update(|config| *field(&mut config.colors) = value);
                }
            });
            button
        })
        .collect();

    section(&column, "Theme");
    let options = available
        .iter()
        .map(|theme| (theme.name.clone(), theme.name.clone()))
        .collect();
    let theme_page = page.clone();
    let color_buttons = buttons.clone();
    let themes_dropdown = choice(options, &config.theme, move |name| {
        let Some(theme) = available.iter().find(|theme| theme.name == name) else {
            return;
        };
        let mut colors = ColorConfig::from_theme(theme);
        let custom = (!themes::builtins().contains(theme)).then(|| theme.clone());
        theme_page.update(|config| {
            config.theme = theme.name.clone();
            config.custom_theme = custom;
            config.colors = colors.clone();
        });
        syncing.set(true);
        for ((_, field), button) in COLORS.iter().zip(&color_buttons) {
            if let Ok(color) = gdk::RGBA::parse(field(&mut colors).as_str()) {
                button.set_rgba(&color);
            }
        }
        syncing.set(false);
    });
    row(&column, "Theme", &themes_dropdown);

    section(&column, "Terminal colors");
    for ((label, _), button) in COLORS.iter().zip(&buttons) {
        row(&column, label, button);
    }

    let save = gtk::Button::with_label("Save as theme");
    let save_page = page.clone();
    save.connect_clicked(move |_| {
        let theme = save_page.context.theme.borrow().clone();
        match themes::save_custom_theme(&theme) {
            Ok(path) => {
                save_page.inform(&format!("Theme saved to {}", path.display()));
            }
            Err(error) => save_page.report(&format!("Could not save the theme: {error}")),
        }
    });
    row(&column, "Current colors", &save);
    hint(
        &column,
        "A saved theme appears in the list the next time Settings opens.",
    );
    column
}

/// Installed monospace families, plus the generic alias.
fn monospace_families(widget: &impl IsA<gtk::Widget>) -> Vec<String> {
    let mut families: Vec<String> = widget
        .pango_context()
        .list_families()
        .iter()
        .filter(|family| family.is_monospace())
        .map(|family| family.name().to_string())
        .collect();
    families.push("Monospace".into());
    families.sort();
    families.dedup();
    families
}

pub fn typography(page: &Page) -> gtk::Box {
    let column = column();
    let config = page.context.config.borrow().typography.clone();
    let families = monospace_families(&page.window);
    let installed = families.contains(&config.font_family);
    let mut options: Vec<(String, String)> = families
        .into_iter()
        .map(|family| (family.clone(), family))
        .collect();
    if !installed {
        options.insert(
            0,
            (
                config.font_family.clone(),
                format!("{} (unavailable)", config.font_family),
            ),
        );
    }

    section(&column, "Font");
    let font_page = page.clone();
    let family = choice(options, &config.font_family, move |family| {
        let family = family.to_string();
        font_page.update(|config| config.typography.font_family = family);
    });
    family.set_enable_search(true);
    family.set_expression(Some(gtk::PropertyExpression::new(
        gtk::StringObject::static_type(),
        gtk::Expression::NONE,
        "string",
    )));
    row(&column, "Font family", &family);
    if !installed {
        hint(
            &column,
            "The configured font is not installed; a fallback is shown.",
        );
    }

    let size_page = page.clone();
    let size = number(
        config.font_size.into(),
        (FONT_SIZE_RANGE.0.into(), FONT_SIZE_RANGE.1.into()),
        1.0,
        0,
        move |value| size_page.update(|config| config.typography.font_size = value as u16),
    );
    row(&column, "Font size", &size);

    let spacing_page = page.clone();
    let spacing = number(
        config.line_spacing,
        LINE_SPACING_RANGE,
        0.05,
        2,
        move |value| spacing_page.update(|config| config.typography.line_spacing = value),
    );
    row(&column, "Line spacing", &spacing);
    column
}
