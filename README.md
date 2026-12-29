# Nexterm (Web Edition)

Nexterm is a terminal emulator for developers and security work, originally built with Rust, GTK4, and VTE4, and migrated to run in the browser with React, TypeScript, Vite, and xterm.js.

## Features

- Independent, reorderable terminal tabs with running-command close confirmation
- Interactive POSIX-style browser sandbox shell with ANSI, 256-color, and TrueColor rendering
- Five built-in dark themes: Cybersecurity, Midnight, Dracula, Nord, and Amber, plus custom saved themes
- Live preferences (Appearance, Typography, Terminal, Security, Shortcuts, Configuration) persisted in `localStorage`
- TOML configuration export and validated import (`nexterm-config.toml`)
- Literal scrollback search with optional case matching (`Ctrl+Shift+F`)
- Right-click context menu (Copy, Paste, Select all, Search, Clear screen, New tab, Close tab)
- Customizable keyboard shortcuts with shell-conflict protection
- Security workspace:
  - Status bar (HUD): user, host, directory, running process, local IP, and VPN indicator
  - Root and SSH alerts: red frame and `ROOT` badge for simulated root (`sudo -i` / `su`), orange frame and `SSH` badge for simulated SSH (`ssh user@host`)
  - Paste guard: confirms multi-line, hidden control/invisible Unicode characters, `curl | bash`, `rm -rf`, disk writes, and fork bombs before pasting
  - Local network panel (`Ctrl+Shift+N`): interface and listening port view (simulated snapshot in browser sandbox)

## Development

```bash
npm install
npm run dev
npm run build
```

## Notes on the Web Migration

Because native GTK4, VTE4, `/proc`, and kernel sockets are unavailable in a browser sandbox:
- The shell runs an interactive in-browser POSIX-style sandbox instead of spawning a host PTY.
- Network interfaces and listening ports in the Network Panel are a simulated snapshot reflecting browser online state.
- Preferences and custom themes are persisted in `localStorage`, while TOML import/export remains compatible with Nexterm's `config.toml` schema.
- Desktop packaging templates (Flatpak, DEB, AppImage) and Rust/GTK4 sources were removed after migrating.
