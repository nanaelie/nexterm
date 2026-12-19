#!/usr/bin/env bash
set -euo pipefail

if [[ $# -gt 1 ]]; then
    echo "Usage: $0 [output-directory]" >&2
    exit 2
fi

ROOT_DIR="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)"
OUTPUT_DIR="${1:-$ROOT_DIR/target/appimage}"
mkdir -p "$OUTPUT_DIR"
OUTPUT_DIR="$(cd -- "$OUTPUT_DIR" && pwd)"

LINUXDEPLOY="${LINUXDEPLOY:-linuxdeploy}"
GTK_PLUGIN="${LINUXDEPLOY_PLUGIN_GTK:-linuxdeploy-plugin-gtk}"
APPIMAGETOOL="${APPIMAGETOOL:-appimagetool}"

require_tool() {
    if ! command -v "$1" >/dev/null 2>&1; then
        echo "Required tool '$1' was not found in PATH." >&2
        exit 1
    fi
}

for tool in cargo pkg-config ldd file find "$LINUXDEPLOY" "$GTK_PLUGIN" "$APPIMAGETOOL"; do
    require_tool "$tool"
done
ICON_CONVERTER=""
if command -v rsvg-convert >/dev/null 2>&1; then
    ICON_CONVERTER="rsvg-convert"
elif command -v magick >/dev/null 2>&1; then
    ICON_CONVERTER="magick"
elif command -v convert >/dev/null 2>&1; then
    ICON_CONVERTER="convert"
else
    echo "Required tool 'rsvg-convert', 'magick', or 'convert' was not found for the AppImage icon." >&2
    exit 1
fi
GTK_PLUGIN_PATH="$(command -v "$GTK_PLUGIN")"
export PATH="$(dirname -- "$GTK_PLUGIN_PATH"):$PATH"
export APPIMAGE_EXTRACT_AND_RUN="${APPIMAGE_EXTRACT_AND_RUN:-1}"

cd "$ROOT_DIR"
if ! pkg-config --exists gtk4 vte-2.91-gtk4; then
    echo "GTK4 and VTE4 development files are required (pkg-config: gtk4, vte-2.91-gtk4)." >&2
    exit 1
fi

cargo build --locked --release

BINARY="$ROOT_DIR/target/release/nexterm"
if ! file "$BINARY" | grep -q 'ELF'; then
    echo "Build did not produce an ELF executable: $BINARY" >&2
    exit 1
fi

if ! LDD_OUTPUT="$(ldd "$BINARY" 2>&1)"; then
    printf '%s\n' "$LDD_OUTPUT" >&2
    echo "Could not inspect the binary's dynamic dependencies." >&2
    exit 1
fi
printf '%s\n' "$LDD_OUTPUT"
if grep -q 'not found' <<<"$LDD_OUTPUT"; then
    echo "The Nexterm binary has unresolved dynamic dependencies." >&2
    exit 1
fi

VERSION="$(sed -n 's/^version = "\([^"]*\)"/\1/p' Cargo.toml | head -n 1)"
if [[ -z "$VERSION" ]]; then
    echo "Could not determine the package version from Cargo.toml." >&2
    exit 1
fi

APPDIR="$(mktemp -d "${TMPDIR:-/tmp}/nexterm-appimage.XXXXXX")"
trap 'rm -rf -- "$APPDIR"' EXIT
chmod 0755 "$APPDIR"

install -Dm755 "$BINARY" "$APPDIR/usr/bin/nexterm"
install -Dm644 data/io.nexterm.Terminal.desktop "$APPDIR/io.nexterm.Terminal.desktop"
install -Dm644 data/io.nexterm.Terminal.desktop \
    "$APPDIR/usr/share/applications/io.nexterm.Terminal.desktop"
install -Dm644 data/io.nexterm.Terminal.svg "$APPDIR/io.nexterm.Terminal.svg"
install -Dm644 data/io.nexterm.Terminal.svg \
    "$APPDIR/usr/share/icons/hicolor/scalable/apps/io.nexterm.Terminal.svg"
install -Dm644 data/io.nexterm.Terminal.metainfo.xml \
    "$APPDIR/usr/share/metainfo/io.nexterm.Terminal.metainfo.xml"
if [[ "$ICON_CONVERTER" == "rsvg-convert" ]]; then
    rsvg-convert -w 256 -h 256 data/io.nexterm.Terminal.svg \
        -o "$APPDIR/io.nexterm.Terminal.png"
elif [[ "$ICON_CONVERTER" == "magick" ]]; then
    magick data/io.nexterm.Terminal.svg -resize 256x256 \
        "$APPDIR/io.nexterm.Terminal.png"
else
    convert data/io.nexterm.Terminal.svg -resize 256x256 \
        "$APPDIR/io.nexterm.Terminal.png"
fi
ln -s io.nexterm.Terminal.png "$APPDIR/.DirIcon"
find "$APPDIR" -type d -exec chmod 0755 {} +
find "$APPDIR" -type f -exec chmod a+r {} +

"$LINUXDEPLOY" \
    --appdir "$APPDIR" \
    --executable "$APPDIR/usr/bin/nexterm" \
    --desktop-file "$APPDIR/io.nexterm.Terminal.desktop" \
    --icon-file "$APPDIR/io.nexterm.Terminal.svg" \
    --plugin gtk

if [[ ! -x "$APPDIR/AppRun" ]]; then
    echo "linuxdeploy did not create an executable AppRun." >&2
    exit 1
fi

for library in libgtk-4.so.1 libvte-2.91-gtk4.so.0; do
    if ! find "$APPDIR/usr/lib" -name "$library" -print -quit | grep -q .; then
        echo "The AppDir is missing $library; GTK4/VTE4 was not bundled." >&2
        exit 1
    fi
done

APPDIR_LIBS="$APPDIR/usr/lib:$APPDIR/usr/lib/$(uname -m)-linux-gnu"
if ! LDD_APPDIR="$(LD_LIBRARY_PATH="$APPDIR_LIBS" ldd -r "$APPDIR/usr/bin/nexterm" 2>&1)"; then
    printf '%s\n' "$LDD_APPDIR" >&2
    echo "Could not resolve the AppDir's dynamic dependencies." >&2
    exit 1
fi
printf '%s\n' "$LDD_APPDIR"
if grep -q 'not found' <<<"$LDD_APPDIR"; then
    echo "The AppDir has unresolved dynamic dependencies." >&2
    exit 1
fi

OUTPUT="$OUTPUT_DIR/Nexterm-$VERSION-$(uname -m).AppImage"
"$APPIMAGETOOL" "$APPDIR" "$OUTPUT"
if [[ ! -s "$OUTPUT" || ! -x "$OUTPUT" ]]; then
    echo "appimagetool did not produce an executable AppImage at $OUTPUT." >&2
    exit 1
fi

echo "AppImage created: $OUTPUT"
