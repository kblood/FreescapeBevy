#!/usr/bin/env bash
# Deploy FreescapeBevy (Castle Master) on N09 (Kubuntu): release build +
# desktop shortcut with icon.
#
# Usage (ON N09, with the repo present — e.g. copied/scp'd to ~/FreescapeBevy):
#   bash deploy-n09.sh [repo_path]
#
# Installs to ~/.local/share/castlemaster/ (binary + data + icon) and a
# .desktop entry in the application menu.
set -euo pipefail

REPO="${1:-$HOME/FreescapeBevy}"
APP_DIR="$HOME/.local/share/castlemaster"
BIN_NAME="freescape-engine"
ICON="$APP_DIR/castlemaster.png"
DESKTOP="$HOME/.local/share/applications/castlemaster.desktop"

if [ ! -f "$REPO/Cargo.toml" ]; then
    echo "ERROR: no Cargo.toml in $REPO — copy the FreescapeBevy repo there first."
    echo "From the dev machine (git-bash):"
    echo "  scp -r /c/Devstuff/GameDev/FreescapeBevy <user>@<n09>:~/FreescapeBevy"
    exit 1
fi

if ! command -v cargo >/dev/null 2>&1; then
    echo "ERROR: cargo not found. Install Rust first:"
    echo "  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh"
    echo "  (log out and back in, then re-run this script)"
    exit 1
fi

# Linux build deps (Debian/Kubuntu): build-essential pkg-config libasound2-dev
if ! dpkg -s libasound2-dev >/dev/null 2>&1; then
    echo "NOTE: libasound2-dev missing — audio linking may fail."
    echo "  sudo apt install build-essential pkg-config libasound2-dev"
fi

echo "==> Building release binary (first build takes several minutes)..."
cd "$REPO"
# bevy is default-features=false, so a window backend feature is required
# (winit: "platform not supported" otherwise); X11 dev libs on Kubuntu.
cargo build --release -p freescape-engine --features x11

BIN="$REPO/target/release/$BIN_NAME"
if [ ! -x "$BIN" ]; then
    echo "ERROR: build did not produce $BIN"
    exit 1
fi

echo "==> Installing to $APP_DIR ..."
mkdir -p "$APP_DIR/data" "$HOME/.local/share/applications"
cp "$BIN" "$APP_DIR/$BIN_NAME"
cp "$REPO/tests/data/CMEDF" "$REPO/tests/data/CMLE" "$REPO/tests/data/BG_RAW.bin" "$REPO/tests/data/CME.DAT" "$REPO/tests/data/CME.EXE" "$APP_DIR/data/"
cp "$REPO/tools/castlemaster-icon.png" "$ICON"
chmod +x "$APP_DIR/$BIN_NAME"

echo "==> Writing desktop entry ..."
cat > "$DESKTOP" <<EOF
[Desktop Entry]
Type=Application
Version=1.0
Name=Castle Master (FreescapeBevy)
GenericName=Freescape engine
Comment=Castle Master running on a Rust/Bevy Freescape engine
Exec=$APP_DIR/$BIN_NAME
Icon=$ICON
Terminal=false
Categories=Game;
Keywords=castle;freescape;bevy;classic;
StartupNotify=false
EOF
chmod +x "$DESKTOP"
command -v update-desktop-database >/dev/null && update-desktop-database "$HOME/.local/share/applications" 2>/dev/null || true
# GNOME/KDE trust for double-click launch (best effort)
command -v gio >/dev/null && gio set "$DESKTOP" metadata::trusted true 2>/dev/null || true

echo
echo "Done!"
echo "  Launch:      $APP_DIR/$BIN_NAME"
echo "  Or find 'Castle Master (FreescapeBevy)' in the application menu."