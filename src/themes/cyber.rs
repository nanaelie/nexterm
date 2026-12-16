use gtk4;
use gtk4::prelude::*;

pub fn apply() {
    let provider = gtk4::CssProvider::new();

    provider.load_from_data(
        "
        window {
            background: #080d0a;
            color: #d7e5dc;
        }

        headerbar {
            background: #080d0a;
            color: #d7e5dc;
            border: none;
            box-shadow: none;
            min-height: 52px;
            padding: 0 12px;
        }

        headerbar:backdrop {
            background: #080d0a;
        }

        .brand {
            color: #00ff9f;
            font-size: 17px;
            font-weight: bold;
            letter-spacing: 2px;
        }

        .subtitle {
            color: #668474;
            font-size: 10px;
            letter-spacing: 1px;
        }

        headerbar separator {
            background: #245339;
            min-height: 16px;
            min-width: 1px;
        }

        .header-button {
            background: transparent;
            color: #00ff9f;
            border: none;
            border-radius: 6px;
            padding: 7px 12px;
            box-shadow: none;
        }

        .header-button:hover {
            background: #14241a;
        }

        notebook {
            background: #080d0a;
            border: none;
        }

        notebook > header {
            background: #080d0a;
            border-bottom: 1px solid #1d3829;
        }

        notebook tab {
            background: #080d0a;
            color: #82978a;
            padding: 10px 18px;
            border: none;
        }

        notebook tab:checked {
            background: #101b14;
            color: #00ff9f;
            box-shadow: inset 0 -2px #00ff9f;
        }

        button {
            color: #00ff9f;
        }
        
        notebook tab {
            padding: 9px 12px 9px 18px;
        }

        .tab-close {
            background: transparent;
            color: #668474;
            border: none;
            border-radius: 4px;
            padding: 0 5px;
            min-width: 20px;
            min-height: 20px;
            box-shadow: none;
        }

        .tab-close:hover {
            background: #382020;
            color: #ff5555;
        }

        notebook tab:checked .tab-close {
            color: #00ff9f;
        }
        "
    );

    if let Some(display) = gtk4::gdk::Display::default() {
        gtk4::style_context_add_provider_for_display(
            &display,
            &provider,
            gtk4::STYLE_PROVIDER_PRIORITY_APPLICATION,
        );
    }
}