#!/bin/bash
set -euo pipefail

APPDIR="${1:-NEXTERM.AppDir}"
mkdir -p "$APPDIR/usr/bin" "$APPDIR/usr/share/applications" "$APPDIR/usr/share/icons/hicolor/scalable/apps"
cargo build --release
install -Dm755 target/release/nexterm "$APPDIR/usr/bin/nexterm"
install -Dm755 /usr/bin/bash "$APPDIR/usr/bin/bash" 2>/dev/null || true
cp data/io.nexterm.Terminal.desktop "$APPDIR/NEXTERM.desktop"
cp data/io.nexterm.Terminal.svg "$APPDIR/NEXTERM.svg"
cp data/io.nexterm.Terminal.desktop "$APPDIR/usr/share/applications/io.nexterm.Terminal.desktop"
cp data/io.nexterm.Terminal.svg "$APPDIR/usr/share/icons/hicolor/scalable/apps/io.nexterm.Terminal.svg"
