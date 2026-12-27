#!/usr/bin/env bash
# Undo dev_register.sh (and remove leftovers of the old Python version).
# It never touches a package install: for that use  sudo apt remove kannada-vedic-ibus
set -u

if command -v dpkg-query >/dev/null 2>&1 \
   && dpkg-query -W -f='${Status}' kannada-vedic-ibus 2>/dev/null | grep -q "install ok installed"; then
  echo "The package kannada-vedic-ibus is installed; this script only removes developer installs."
  echo "Remove the package with:  sudo apt remove kannada-vedic-ibus"
  exit 1
fi

SYS_XML="/usr/share/ibus/component/kannada-vedic.xml"
USER_XML="$HOME/.local/share/ibus/component/kannada-vedic.xml"
BIN="$HOME/.local/bin/kannada-vedic-ibus"
DEV_DIR="$HOME/.local/share/kannada-vedic-ibus-dev"
OLD_PY="$HOME/.local/share/kannada-vedic-ibus"      # the old Python version

pkill -x kannada-vedic-ibus 2>/dev/null || true

# Only a component file that starts our developer copy of the program is removed.
if [ -f "$SYS_XML" ] && grep -q "$BIN" "$SYS_XML"; then
  sudo rm -f "$SYS_XML" && echo "Removed $SYS_XML"
fi
if [ -f "$USER_XML" ] && grep -q -E "$BIN|ibus_engine.py" "$USER_XML"; then
  rm -f "$USER_XML" && echo "Removed $USER_XML"
fi
[ -f "$USER_XML.bak" ] && mv "$USER_XML.bak" "$USER_XML" && echo "Restored $USER_XML"
[ -f "$BIN" ] && rm -f "$BIN" && echo "Removed $BIN"
[ -d "$DEV_DIR" ] && rm -rf "$DEV_DIR" && echo "Removed $DEV_DIR"
if [ -f "$OLD_PY/ibus_engine.py" ]; then
  rm -rf "$OLD_PY" && echo "Removed the old Python version: $OLD_PY"
fi
[ -f "$HOME/.local/share/fonts/Kaveri.ttf" ] && rm -f "$HOME/.local/share/fonts/Kaveri.ttf" && echo "Removed the old test font Kaveri.ttf"

if command -v ibus >/dev/null 2>&1; then
  ibus write-cache >/dev/null 2>&1
  ibus restart >/dev/null 2>&1
fi
echo "Done. If 'Kannada Vedic' is still in your input-method list, remove it in ibus-setup."
echo "Your settings (~/.config/kannada-ime/settings.txt) and the Arkavathi font were left in place."
