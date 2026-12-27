#!/usr/bin/env bash
# Developer install: register the freshly built engine with IBus, without a .deb.
#
#   bash ibus/tools/dev_register.sh            uses ibus/target/release/kannada-vedic-ibus
#   bash ibus/tools/dev_register.sh /path/bin  uses another binary
#
# It uses the same layout as the package, except that the program lives in
# ~/.local/bin (a path without spaces: IBus cannot start a program from a path
# that contains spaces) and the component file is written with sudo to
# /usr/share/ibus/component (IBus on Linux Mint did not read it from your home folder).
#
# Undo with:  bash ibus/tools/dev_unregister.sh
set -eu

HERE="$(cd "$(dirname "$0")/.." && pwd)"
ROOT="$(cd "$HERE/.." && pwd)"
SRC_BIN="$(readlink -f "${1:-$HERE/target/release/kannada-vedic-ibus}")"
BIN_DIR="$HOME/.local/bin"
BIN="$BIN_DIR/kannada-vedic-ibus"
DEV_DIR="$HOME/.local/share/kannada-vedic-ibus-dev"
ICON="$DEV_DIR/kannada-vedic-ibus.png"
SYS_XML="/usr/share/ibus/component/kannada-vedic.xml"
USER_XML="$HOME/.local/share/ibus/component/kannada-vedic.xml"

if command -v dpkg-query >/dev/null 2>&1 \
   && dpkg-query -W -f='${Status}' kannada-vedic-ibus 2>/dev/null | grep -q "install ok installed"; then
  echo "The package kannada-vedic-ibus is installed. This developer script would clash with it."
  echo "Remove the package first:  sudo apt remove kannada-vedic-ibus"
  exit 1
fi
if [ ! -x "$SRC_BIN" ]; then
  echo "The program is not built yet: $SRC_BIN"
  echo "Build it first:  cd \"$HERE\" && cargo build --release"
  exit 1
fi
if ! command -v ibus >/dev/null 2>&1; then
  echo "IBus is not installed:  sudo apt install ibus"
  exit 1
fi

pkill -x kannada-vedic-ibus 2>/dev/null || true
sleep 1
mkdir -p "$BIN_DIR" "$DEV_DIR"
if [ "$SRC_BIN" != "$(readlink -f "$BIN" 2>/dev/null || echo "$BIN")" ]; then
  cp -f "$SRC_BIN" "$BIN"
fi
chmod 755 "$BIN"

# The engine icon, in a path without spaces. Without it IBus shows a generic keyboard.
ICON_XML=input-keyboard
if [ -f "$ROOT/assets/icons/on_64.png" ]; then
  cp -f "$ROOT/assets/icons/on_64.png" "$ICON"
  ICON_XML="$ICON"
fi

VERSION="$("$BIN" --version | awk '{print $2}')"
TMP_XML="$(mktemp)"
trap 'rm -f "$TMP_XML"' EXIT
cat > "$TMP_XML" <<XMLEOF
<?xml version="1.0" encoding="utf-8"?>
<component>
  <name>org.freedesktop.IBus.KannadaVedic</name>
  <description>Kannada Vedic phonetic input</description>
  <exec>$BIN --ibus</exec>
  <version>$VERSION</version>
  <author>Kannada Vedic IME</author>
  <license>MIT OR Apache-2.0</license>
  <homepage>https://github.com/fellowshipofhogwarts/kannada-vedic-ime</homepage>
  <textdomain>kannada-vedic-ibus</textdomain>
  <engines>
    <engine>
      <name>kannada-vedic</name>
      <language>kn</language>
      <license>MIT OR Apache-2.0</license>
      <author>Kannada Vedic IME</author>
      <icon>$ICON_XML</icon>
      <layout>default</layout>
      <longname>Kannada Vedic</longname>
      <description>Phonetic Kannada typing with Vedic accents</description>
      <rank>0</rank>
    </engine>
  </engines>
</component>
XMLEOF

# A user-level component file with the same name (an older install) would clash.
if [ -f "$USER_XML" ]; then
  mv -f "$USER_XML" "$USER_XML.bak"
  echo "Moved your user-level component file to $USER_XML.bak"
fi

echo "Installing the component file (sudo asks for your password):"
sudo install -m 644 "$TMP_XML" "$SYS_XML"
echo "Program:        $BIN  (version $VERSION)"
echo "Component file: $SYS_XML"

ibus write-cache >/dev/null 2>&1 || true
ibus restart >/dev/null 2>&1 || true
sleep 6

if ibus list-engine 2>/dev/null | grep -q "kannada-vedic"; then
  echo
  echo "IBus can see the engine 'kannada-vedic'."
  echo "Switch to it with:   ibus engine kannada-vedic"
else
  echo
  echo "IBus does not list the engine yet. Run:  bash linux/diagnose.sh   and send the output."
  exit 1
fi
