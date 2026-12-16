# NEXTERM

NEXTERM is a native Linux terminal emulator built with Rust, GTK4, and VTE4.

## Features

- Independent reorderable terminal tabs
- Bash, Zsh, Fish, and detected custom-shell support
- Native terminal output search
- Copy, paste, and context-menu actions
- Cybersecurity, Midnight, Dracula, Nord, and Light themes
- Persistent TOML configuration
- Custom CSD header and window controls
- Keyboard shortcuts and font scaling
- Confirmation for closing active sessions
- Desktop entry, AppStream metadata, DEB, AppImage, and Flatpak packaging templates

## Requirements

- Linux with GTK 4.10 or newer
- VTE 0.74 or newer
- Rust 1.85 or newer for development
- A current Bash, Zsh, or Fish installation

Ubuntu 26.04 dependencies can be installed with:

```bash
sudo apt install libgtk-4-dev libvte-2.91-gtk4-dev
```

## Build and run

```bash
cargo build
cargo run
```

Release build:

```bash
cargo build --release
./target/release/nexterm
```

## Configuration

Configuration is stored at `~/.config/nexterm/config.toml`. Invalid numeric values are clamped and invalid configuration falls back safely without replacing unrelated settings.

## Keyboard shortcuts

| Shortcut | Action |
|---|---|
| Ctrl+Shift+T | New tab |
| Ctrl+Shift+W | Close tab |
| Ctrl+PageUp | Previous tab |
| Ctrl+PageDown | Next tab |
| Ctrl+Shift+C | Copy |
| Ctrl+Shift+V | Paste |
| Ctrl+Shift+F | Search |
| Ctrl+Plus | Increase font |
| Ctrl+Minus | Decrease font |
| Ctrl+0 | Reset font |
| F11 | Fullscreen |
| Escape | Close terminal search |

## Packaging

The desktop entry, icon, and AppStream metadata are in `data/`. Build a DEB with:

```bash
cargo install cargo-deb
./packaging/build-deb.sh
```

Prepare an AppImage AppDir:

```bash
./packaging/nexterm-appimage.sh
```

Build Flatpak:

```bash
flatpak-builder --force-clean build-dir io.nexterm.Terminal.yml
```

## Troubleshooting

- If no shell launches, verify that `/bin/bash` or the shell configured in Settings exists.
- If GTK/VTE headers are missing, install the Ubuntu development packages listed above.
- Terminal process cleanup depends on the Linux PTY and closing the terminal widget; closing the last tab follows the configured close behavior.
