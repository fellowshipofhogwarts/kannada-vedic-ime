#!/usr/bin/env bash
# Collects the facts needed when something does not work. Changes nothing.
#   bash linux/diagnose.sh        and paste everything it prints into the bug report.
# The log it shows records events only (start, errors), never what you type.
set -u
PKG=kannada-vedic-ibus
ENGINE=kannada-vedic
LOG="${XDG_CACHE_HOME:-$HOME/.cache}/kannada-ime/ibus.log"
SETTINGS="${XDG_CONFIG_HOME:-$HOME/.config}/kannada-ime/settings.txt"
have() { command -v "$1" >/dev/null 2>&1; }
sec() { printf '\n== %s\n' "$1"; }

sec "system"
echo "session: ${XDG_SESSION_TYPE:-unknown}   arch: $(uname -m)"
(have lsb_release && lsb_release -ds) || grep -m1 PRETTY_NAME /etc/os-release 2>/dev/null || true

sec "input method variables (usually 'ibus' or empty on Mint)"
echo "GTK=${GTK_IM_MODULE:-} QT=${QT_IM_MODULE:-} XMODIFIERS=${XMODIFIERS:-}"

sec "ibus"
if have ibus; then ibus version 2>&1; else echo "ibus is not installed"; fi
pgrep -a ibus-daemon || echo "ibus-daemon is not running"

sec "package"
if have dpkg-query && st="$(dpkg-query -W -f='${Status} ${Version}' "$PKG" 2>/dev/null)" && [ -n "$st" ]; then
  echo "$PKG: $st"
else
  echo "$PKG is not installed as a package (developer registration, or not installed)"
fi

sec "engine listed by ibus?"
if have ibus && ibus list-engine 2>/dev/null | grep -i -B1 "$ENGINE"; then :; else echo "NOT LISTED"; fi

sec "files"
for f in /usr/share/ibus/component/kannada-vedic.xml "$HOME/.local/share/ibus/component/kannada-vedic.xml"; do
  if [ -f "$f" ]; then echo "found    $f"; else echo "missing  $f"; fi
done
exec_line="$(sed -n 's:.*<exec>\(.*\) --ibus</exec>.*:\1:p' /usr/share/ibus/component/kannada-vedic.xml 2>/dev/null | head -n1)"
for b in "$exec_line" /usr/lib/$PKG/$PKG "$HOME/.local/bin/$PKG"; do
  [ -n "$b" ] || continue
  if [ -x "$b" ]; then echo "found    $b"; : "${BIN:=$b}"; else echo "missing  $b"; fi
done
icon="$(sed -n 's:.*<icon>\(.*\)</icon>.*:\1:p' /usr/share/ibus/component/kannada-vedic.xml 2>/dev/null | head -n1)"
if [ -n "$icon" ]; then [ -f "$icon" ] && echo "found    $icon" || echo "missing  $icon (the icon named in the component file)"; fi
if [ -d "$HOME/.local/share/kannada-vedic-ibus" ]; then
  echo "LEFTOVER: $HOME/.local/share/kannada-vedic-ibus (the old Python version; run ibus/tools/dev_unregister.sh)"
fi

sec "program"
BIN="${BIN:-}"
if [ -n "$BIN" ]; then
  "$BIN" --version 2>&1
  "$BIN" --selftest 2>&1 | tail -n 3
else
  echo "no program found"
fi

sec "engine process (starts when you first type with the engine selected)"
pgrep -af "$PKG" || echo "not running"
echo "active engine: $(have ibus && ibus engine 2>/dev/null || echo unknown)"

sec "settings ($SETTINGS)"
cat "$SETTINGS" 2>&1

sec "fonts: there should be ONE Arkavathi and no Kaveri"
if have fc-list; then
  fc-list | grep -i -E "kaveri|arkavathi" || echo "none found"
  echo "fontconfig picks for Arkavathi:"; fc-match "Arkavathi" family file
else
  echo "fc-list not found"
fi

sec "LibreOffice"
(libreoffice --version 2>/dev/null || soffice --version 2>/dev/null) | head -n 1
have libreoffice || have soffice || echo "not found"

sec "last log lines ($LOG)"
tail -n 25 "$LOG" 2>&1
