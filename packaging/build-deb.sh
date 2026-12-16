#!/bin/bash
set -euo pipefail
cargo build --release
if command -v cargo-deb >/dev/null 2>&1; then
  cargo deb
else
  echo "cargo-deb is required: cargo install cargo-deb"
  exit 1
fi
