#!/usr/bin/env sh
# Zen Pulse by Maqam — 1-line Unix (macOS / Linux) Installer
set -eu
INSTALL_DIR="${HOME}/.local/bin"
DATA_DIR="${HOME}/.local/share/zen-pulse"
mkdir -p "$INSTALL_DIR" "$DATA_DIR"

if [ -f "./target/release/zen-pulse-mcp" ]; then
  cp ./target/release/zen-pulse "$INSTALL_DIR/zen-pulse"
  cp ./target/release/zen-pulse-mcp "$INSTALL_DIR/zen-pulse-mcp"
  cp -r ./packs ./studio "$DATA_DIR/"
  chmod +x "$INSTALL_DIR/zen-pulse" "$INSTALL_DIR/zen-pulse-mcp"
  echo "Installed Zen Pulse to $INSTALL_DIR (packs/studio in $DATA_DIR)"
else
  echo "Run 'cargo build --release --workspace' first, or download a release tarball."
  exit 1
fi
