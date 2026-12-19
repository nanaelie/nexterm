
use gtk4 as gtk;

use super::Theme;

thread_local! {
    static PROVIDER: gtk::CssProvider = {
        let provider = gtk::CssProvider::new();
        if let Some(display) = gtk::gdk::Display::default() {
            gtk::style_context_add_provider_for_display(
                &display,
                &provider,
                gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
            );
        }
        provider
    };
}

pub fn apply(theme: &Theme, padding: i32) {
    if let Some(settings) = gtk::Settings::default() {
        settings.set_gtk_application_prefer_dark_theme(true);
    }
    PROVIDER.with(|provider| provider.load_from_data(&sheet(theme, padding)));
}

fn sheet(theme: &Theme, padding: i32) -> String {
    let muted = theme.muted.as_deref().unwrap_or(&theme.foreground);
    let template = r"
window {
    border-radius: 14px;
    background-color: @terminal;
    background-image: radial-gradient(circle, #00ff9f15 1px, transparent 1px);
    background-size: 20px 20px;
    color: @fg;
}
window headerbar {
    background-color: @terminal;
    background-image: radial-gradient(circle, #00ff9f15 1px, transparent 1px);
    background-size: 20px 20px;
    color: @fg;
    border-bottom: 1px solid @border;
    box-shadow: none;
    min-height: 34px;
}
window > box {
    border-radius: 10px;
}
.about-window, .about-window.csd { border: none; outline: none; box-shadow: none; }
.main-root,
.preferences-root {
    background-color: @terminal;
    background-image: radial-gradient(circle, #00ff9f15 1px, transparent 1px);
    background-size: 20px 20px;
    border-radius: 10px;
}
label { color: inherit; }

notebook, notebook > stack {
    background: transparent;
    border: none;
}
notebook > header {
    background: transparent;
    border: none;
    padding: 0;
}
notebook > header > tabs { margin: 0; }
notebook > header > tabs > tab { background: transparent; color: @muted; min-height: 24px; padding: 3px 4px 3px 10px; margin: 3px 2px 0 2px; border: none; border-radius: 10px; box-shadow: none; transition: background 120ms, color 120ms; }
notebook > header > tabs > tab:hover { background: @secondary; color: @fg; }
.preferences-notebook > header > tabs > tab,
.preferences-notebook > header > tabs > tab:hover,
.preferences-notebook > header > tabs > tab:checked,
.preferences-notebook > header > tabs > tab:focus,
.preferences-notebook > header > tabs > tab:focus-visible {
    border: none;
    border-left: none;
    border-right: none;
    outline-style: none;
    outline-width: 0;
    box-shadow: none;
}
notebook > header > tabs > tab:checked { background: @secondary; color: @fg; }
.tab-exited { color: #ff4d6d; }

.main-root { border: 2px solid transparent; }
.main-root.alert-root { border-color: #ff4d6d; }
.main-root.alert-ssh { border-color: #ffbd4a; }
.badge { font-family: monospace; font-size: smaller; font-weight: bold; color: #ffbd4a; }
.badge.alert-root, .alert-root .hud .badge { color: #ff4d6d; }
.hud { font-family: monospace; font-size: 0.8em; color: @muted; border-top: 1px solid @border; padding: 3px 10px; min-height: 24px; }
.hud .secure { color: @accent; }
.hud button { min-height: 16px; padding: 0 6px; }
.network-panel { border-left: 1px solid @border; padding: 6px 10px; font-family: monospace; font-size: 0.85em; }

.app-header {
    background: transparent;
    color: @fg;
    padding: 6px 10px;
    min-height: 30px;
}
 .header-section { color: @muted; font-size: smaller; letter-spacing: 1px; }
.header-title { color: @fg; font-size: 0.95em; font-weight: 600; letter-spacing: 0px; }

.brand { color: @accent; font-family: monospace; font-weight: bold; letter-spacing: 2px; padding: 0 4px; }
.section { color: @accent; font-weight: bold; margin-top: 4px; }
.hint { color: @muted; font-size: smaller; }
.error { color: #ff4d6d; }
.warning { color: #ffbd4a; }

button { background: @secondary; color: @fg; border: 1px solid @border; border-radius: 4px; box-shadow: none; text-shadow: none; min-height: 22px; padding: 2px 8px; }
button:hover { border-color: @accent; }
button:focus,
button:focus-visible,
button:focus-within {
    outline: none;
    outline-width: 0;
    box-shadow: none;
}
button:disabled { color: @muted; }

window.confirm-dialog-window {
    background: transparent;
    border: none;
    outline: none;
    box-shadow: none;
    }
.confirm-dialog {
    background: @terminal;
    color: @fg;
    border: 1px solid @border;
    border-radius: 10px;
    padding: 14px 20px;
}
.confirm-title {
    color: @fg;
    font-size: 1.25em;
    font-weight: 700;
}
.confirm-detail {
    color: @muted;
    font-size: 0.95em;
}
.confirm-actions { margin-top: 4px; }
button.confirm-cancel,
button.confirm-destructive,
button.confirm-primary {
    min-height: 34px;
    border: 1px solid @border;
    border-radius: 6px;
    outline: none;
    box-shadow: none;
}
button.confirm-cancel {
    background: @secondary;
    color: @fg;
}
button.confirm-destructive {
    background: alpha(#ff4d6d, 0.12);
    color: #ff7a91;
    border-color: alpha(#ff4d6d, 0.35);
}
button.confirm-primary {
    background: @secondary;
    color: @fg;
}
button.confirm-cancel:hover,
button.confirm-primary:hover {
    background: alpha(@accent, 0.12);
    border-color: @border;
}
button.confirm-destructive:hover {
    background: alpha(#ff4d6d, 0.2);
    border-color: alpha(#ff4d6d, 0.45);
}
button.confirm-cancel:focus,
button.confirm-destructive:focus,
button.confirm-primary:focus,
button.confirm-cancel:focus-visible,
button.confirm-destructive:focus-visible,
button.confirm-primary:focus-visible {
    outline: none;
    outline-width: 0;
    box-shadow: none;
    border-color: @border;
}
button.flat, button.tab-close { background: transparent; border-color: transparent; color: @muted; min-width: 22px; padding: 1px 4px; }
button.settings-close { min-width: 30px; padding: 0; }
button.flat:hover, button.flat:checked { background: @secondary; color: @accent; border-color: transparent; }
menubutton.flat > button { background: transparent; border-color: transparent; color: @muted; min-width: 22px; padding: 1px 4px; }
menubutton.flat > button:hover, menubutton.flat > button:checked { background: @secondary; color: @accent; border-color: transparent; }
button.tab-close { min-height: 18px; min-width: 18px; padding: 0; }
button.tab-close:hover, button.window-close:hover { background: alpha(#ff4d6d, 0.18); color: #ff4d6d; border-color: transparent; }

entry, spinbutton { background: @secondary; color: @fg; border: 1px solid @border; border-radius: 4px; box-shadow: none; min-height: 26px; }
entry:focus-within, spinbutton:focus-within { outline-color: @accent; border-color: @accent; }
entry.error { border-color: #ff4d6d; }
spinbutton > button { border: none; }
switch { background: @secondary; border: 1px solid @border; }
switch:checked { background: alpha(@accent, 0.4); }
switch > slider { background: @fg; box-shadow: none; }
dropdown > button { font-weight: normal; }
selection { background: @selection; color: @fg; }

popover > contents, popover > arrow { background: @secondary; color: @fg; border: 1px solid @border; box-shadow: none; }
popover listview, popover list { background: transparent; color: @fg; }
popover modelbutton { min-height: 24px; padding: 1px 8px; border-radius: 3px; }
popover modelbutton:hover, popover row:hover, popover row:selected { background: alpha(@accent, 0.15); }
popover modelbutton:disabled { color: @muted; }

.search-bar {
    background-color: @secondary;
    background-image: radial-gradient(circle, #00ff9f15 1px, transparent 1px);
    background-size: 20px 20px;
    border-top: 1px solid @border;
    padding: 3px 6px;
}
.terminal-page {
    background: transparent;
    color: @fg;
}
.terminal-page vte-terminal { background: transparent; padding: @paddingpx; }
.terminal-page scrollbar { background: transparent; border: none; }
scrollbar, scrollbar > range, scrollbar > range > trough { background: transparent; border: none; margin: 0; padding: 0; min-width: 0; }
scrollbar.vertical > range > trough > slider { min-width: 3px; min-height: 24px; margin: 0 1px; border: none; border-radius: 3px; background: alpha(@muted, 0.55); }
scrollbar.vertical > range > trough > slider:hover { background: @accent; }
";
    // `@bg` is replaced after the longer names that start the same way.
    template
        .replace("@border", &theme.border)
        .replace("@bg", &theme.background)
        .replace("@fg", &theme.foreground)
        .replace("@muted", muted)
        .replace("@accent", &theme.accent)
        .replace("@secondary", &theme.secondary)
        .replace("@selection", &theme.selection)
        .replace("@terminal", &theme.terminal_background)
        .replace("@padding", &padding.to_string())
}
