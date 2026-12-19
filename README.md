# Nexterm

Nexterm is a native Linux terminal emulator built with Rust, GTK4, and VTE4.

## Features

- Independent, reorderable terminal tabs in a single compact top bar
- Real shells through VTE: `$SHELL` by default, any shell listed in `/etc/shells`
- ANSI, 256-color and TrueColor output with a full 16-color palette per theme
- Literal search in the scrollback, with optional case matching
- Context menu: copy, paste, select all, search, clear screen, new and close tab
- Dark themes: Cybersecurity, Midnight, Dracula, Nord, Amber, plus your own
- Live preferences (colors, fonts, terminal behavior, shortcuts), saved automatically
- Configuration import and export with validation
- Confirmation before closing a terminal that is still running a command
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

## Main menu

The ☰ button opens: new tab, new window, search, network panel, full screen, settings, shortcuts, About and Quit.

## Security workspace

Each feature has its own switch in Settings → Security. All of them work locally: nothing is sent, scanned or run on your behalf.

- **Status bar**: user, host, directory, running process, local IP and VPN.
- **Root and SSH alerts**: red frame and tab badge for root, orange for SSH. Only local processes are inspected, so becoming root on a remote server is not detected.
- **Paste guard**: asks before pasting several lines, hidden characters or risky commands. It is a safety net, not a guarantee. Text dropped or typed is not checked.
- **Network panel** (Ctrl+Shift+N): local interfaces and listening ports. VPNs are recognized by interface name; process names are shown for your own processes only.

## Configuration

Preferences are stored in `~/.config/nexterm/config.toml` and written atomically. User themes are read from `~/.config/nexterm/themes/*.toml`.

- A file that cannot be read or holds invalid values is copied to `config.toml.bak`; Nexterm starts with safe values and tells you why.
- An import is refused as a whole if any value is invalid. A shell that is not listed on the system is never applied from an imported file.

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
| Enter / Shift+Enter | Next / previous match |
| Ctrl+, | Settings |
| Ctrl+Plus | Increase font |
| Ctrl+Minus | Decrease font |
| Ctrl+0 | Reset font |
| F11 | Fullscreen |
| Escape | Close terminal search |

All shortcuts except the search keys can be changed in Settings. Plain Ctrl+letter and Alt+letter are reserved for the shell.

## Packaging

The desktop entry, icon, and AppStream metadata are in `data/`. Build a DEB with:

```bash
cargo install cargo-deb
./packaging/build-deb.sh
```

Build an AppImage (requires `linuxdeploy`, `linuxdeploy-plugin-gtk`,
`appimagetool`, and the GTK4/VTE4 development files):

```bash
./packaging/nexterm-appimage.sh [output-directory]
```

The script bundles GTK4/VTE4 and their runtime resources. It leaves shells
provided by the host system available to Nexterm; it does not bundle Bash.

Build Flatpak (the manifest builds VTE 0.84.0 from a checksummed release
archive, downloads checksummed Cargo sources, and uses the GNOME 50 runtime
plus its Rust SDK extension):

```bash
flatpak-builder --force-clean --user build-dir io.nexterm.Terminal.yml
```

When `Cargo.lock` changes, regenerate `cargo-sources.json` with the
[flatpak-cargo-generator](https://github.com/flatpak/flatpak-builder-tools/tree/master/cargo)
before building. This lets Flatpak compile offline without relying on a
pre-populated Cargo cache.

## Troubleshooting

- If no shell launches, verify that `/bin/bash` or the shell configured in Settings exists.
- If GTK/VTE headers are missing, install the Ubuntu development packages listed above.
- Closing a tab or window sends SIGHUP to the shell and its foreground job. Commands started with `nohup` or `setsid` keep running, as in other terminals.
- The Flatpak template runs the shell inside the sandbox, not on the host.
