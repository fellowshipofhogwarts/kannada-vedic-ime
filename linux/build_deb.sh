#!/usr/bin/env bash
# Build the Debian package  kannada-vedic-ibus_<version>_<arch>.deb
#
#   cargo build --release --locked --manifest-path ibus/Cargo.toml     (once)
#   bash linux/build_deb.sh                  -> dist/kannada-vedic-ibus_<version>_<arch>.deb
#
# Needs dpkg-deb (on every Mint / Ubuntu / Debian). Optional environment:
#   BIN      the program to package   (default: ibus/target/release/kannada-vedic-ibus)
#   OUT_DIR  where the .deb goes      (default: dist)
#
# The version comes from ibus/Cargo.toml, so the package, the program and the
# release tag can never disagree.
set -euo pipefail

HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/.." && pwd)"
BIN="${BIN:-$ROOT/ibus/target/release/kannada-vedic-ibus}"
OUT="${OUT_DIR:-$ROOT/dist}"
NAME=kannada-vedic-ibus
LIB="usr/lib/$NAME"
SHARE="usr/share/$NAME"
DOC="usr/share/doc/$NAME"
ICON="usr/share/icons/hicolor/64x64/apps/$NAME.png"
FONT="usr/share/fonts/truetype/arkavathi/Arkavathi.ttf"

die() { echo "build_deb.sh: $*" >&2; exit 1; }

# ---- inputs ---------------------------------------------------------------
VERSION="$(grep -m1 '^version *=' "$ROOT/ibus/Cargo.toml" | sed 's/.*"\(.*\)".*/\1/')"
[ -n "$VERSION" ] || die "cannot read the version from ibus/Cargo.toml"

[ -x "$BIN" ] || die "the program is not built: $BIN
Build it first:  cargo build --release --locked --manifest-path ibus/Cargo.toml"
for f in fonts/Arkavathi.ttf fonts/OFL.txt LICENSE-MIT LICENSE-APACHE assets/icons/on_64.png \
         linux/Kannada-Vedic-Writer.ott linux/README-LINUX.md linux/diagnose.sh; do
  [ -f "$ROOT/$f" ] || die "missing file: $f"
done
command -v dpkg-deb >/dev/null || die "dpkg-deb not found (this script runs on Debian, Ubuntu or Mint)"

# Refuse to package a stale program.
BIN_VERSION="$("$BIN" --version | awk '{print $2}')"
[ "$BIN_VERSION" = "$VERSION" ] || die "the program is version $BIN_VERSION but ibus/Cargo.toml says $VERSION: rebuild it"

# The program may only depend on libraries that the package declares.
for lib in $(readelf -d "$BIN" 2>/dev/null | sed -n 's/.*(NEEDED).*\[\(.*\)\]/\1/p'); do
  case "$lib" in
    libc.so.6|libm.so.6|libgcc_s.so.1|libdl.so.2|libpthread.so.0|librt.so.1|ld-linux-*.so.*) ;;
    *) die "the program needs $lib, which the package does not depend on: add its package to Depends below" ;;
  esac
done

ARCH="$(dpkg --print-architecture)"
# Oldest glibc the program really needs (so the package installs on every system that can run it).
GLIBC="$(objdump -T "$BIN" 2>/dev/null | grep -o 'GLIBC_[0-9][0-9.]*' | sed 's/GLIBC_//' | sort -V | tail -n1 || true)"
[ -n "$GLIBC" ] || GLIBC=2.34

# ---- the package tree -----------------------------------------------------
PKG="$(mktemp -d)"
trap 'rm -rf "$PKG"' EXIT
chmod 755 "$PKG"
install -d -m 755 "$PKG/$LIB" "$PKG/$SHARE" "$PKG/$DOC" "$PKG/usr/bin" \
  "$PKG/usr/share/ibus/component" "$PKG/usr/share/icons/hicolor/64x64/apps" \
  "$PKG/usr/share/fonts/truetype/arkavathi"

install -m 755 "$BIN"                                  "$PKG/$LIB/$NAME"
install -m 644 "$ROOT/assets/icons/on_64.png"          "$PKG/$ICON"
install -m 644 "$ROOT/fonts/Arkavathi.ttf"             "$PKG/$FONT"
install -m 644 "$ROOT/fonts/OFL.txt"                   "$PKG/$SHARE/OFL.txt"
install -m 644 "$HERE/Kannada-Vedic-Writer.ott"        "$PKG/$SHARE/Kannada-Vedic-Writer.ott"
install -m 644 "$ROOT/LICENSE-MIT" "$ROOT/LICENSE-APACHE" "$PKG/$DOC/"
install -m 644 "$HERE/README-LINUX.md"                 "$PKG/$DOC/README.md"
install -m 755 "$HERE/diagnose.sh"                     "$PKG/usr/bin/kannada-vedic-diagnose"

cat > "$PKG/$DOC/copyright" <<COPYRIGHT
Kannada Vedic IME: https://github.com/fellowshipofhogwarts/kannada-vedic-ime

Program: Copyright (c) 2026 Shashank Koundinya Banavathi Rajashekara
  MIT OR Apache-2.0, at your option (see LICENSE-MIT and LICENSE-APACHE in this folder).

Font Arkavathi: a modified version of Goda by Venkatesh.
  Goda: Copyright (c) 2014, Parankusacar Institute of Vedic Studies, with Reserved
  Font Name "Goda". Based on earlier work: Copyright (c) 2002, Indian Institute of Science.
  Modifications: Copyright (c) 2026 Shashank Koundinya Banavathi Rajashekara.
  Licensed under the SIL Open Font License 1.1 (see /$SHARE/OFL.txt).
COPYRIGHT
chmod 644 "$PKG/$DOC/copyright"

# The component file tells IBus about the engine. Everything it names is installed above.
cat > "$PKG/usr/share/ibus/component/kannada-vedic.xml" <<XML
<?xml version="1.0" encoding="utf-8"?>
<component>
  <name>org.freedesktop.IBus.KannadaVedic</name>
  <description>Kannada Vedic phonetic input</description>
  <exec>/$LIB/$NAME --ibus</exec>
  <version>$VERSION</version>
  <author>Kannada Vedic IME</author>
  <license>MIT OR Apache-2.0</license>
  <homepage>https://github.com/fellowshipofhogwarts/kannada-vedic-ime</homepage>
  <textdomain>$NAME</textdomain>
  <engines>
    <engine>
      <name>kannada-vedic</name>
      <language>kn</language>
      <license>MIT OR Apache-2.0</license>
      <author>Kannada Vedic IME</author>
      <icon>/$ICON</icon>
      <layout>default</layout>
      <longname>Kannada Vedic</longname>
      <description>Phonetic Kannada typing with Vedic accents</description>
      <rank>0</rank>
    </engine>
  </engines>
</component>
XML
chmod 644 "$PKG/usr/share/ibus/component/kannada-vedic.xml"

# Copies the Writer template into every LibreOffice profile of the user.
cat > "$PKG/usr/bin/kannada-vedic-writer-template" <<'TEMPLATE'
#!/bin/sh
# Copy the LibreOffice Writer template (Arkavathi for Latin, Asian and Kannada text)
# into your LibreOffice profile(s).
set -eu
src=/usr/share/kannada-vedic-ibus/Kannada-Vedic-Writer.ott
cfg="${XDG_CONFIG_HOME:-$HOME/.config}"
found=0
for p in "$cfg"/libreoffice/*/user "$HOME"/.var/app/org.libreoffice.LibreOffice/config/libreoffice/*/user; do
  [ -d "$p" ] || continue
  mkdir -p "$p/template" && cp -f "$src" "$p/template/" && echo "Installed in $p/template" && found=1
done
if [ "$found" = 0 ]; then
  d="$cfg/libreoffice/4/user/template"
  mkdir -p "$d" && cp -f "$src" "$d/" && echo "Installed in $d (LibreOffice has not been started yet)"
fi
echo "In Writer: File > New > Templates > My Templates > Kannada-Vedic-Writer"
TEMPLATE
chmod 755 "$PKG/usr/bin/kannada-vedic-writer-template"

SIZE="$(du -sk "$PKG" | cut -f1)"

# ---- control files --------------------------------------------------------
install -d -m 755 "$PKG/DEBIAN"
cat > "$PKG/DEBIAN/control" <<CONTROL
Package: $NAME
Version: $VERSION
Section: utils
Priority: optional
Architecture: $ARCH
Depends: ibus, fontconfig, libc6 (>= $GLIBC), libgcc-s1
Installed-Size: $SIZE
Maintainer: Shashank Koundinya Banavathi Rajashekara <noreply@users.noreply.github.com>
Homepage: https://github.com/fellowshipofhogwarts/kannada-vedic-ime
Description: Phonetic Kannada input method with Vedic accents (IBus)
 Type Kannada with English letters (Baraha style), including the Vedic accent
 marks. Installs the IBus engine "Kannada Vedic", the Arkavathi font and a
 LibreOffice Writer template. Tested on Linux Mint 22 (X11).
CONTROL

cat > "$PKG/DEBIAN/postinst" <<'POSTINST'
#!/bin/sh
set -e
if [ "$1" = configure ]; then
  command -v fc-cache >/dev/null 2>&1 && fc-cache -f /usr/share/fonts/truetype/arkavathi || true
  echo "Kannada Vedic: run 'ibus restart' (or log out and in), then add it in ibus-setup > Input Method > Kannada."
fi
exit 0
POSTINST

cat > "$PKG/DEBIAN/postrm" <<'POSTRM'
#!/bin/sh
set -e
command -v fc-cache >/dev/null 2>&1 && fc-cache -f || true
exit 0
POSTRM
chmod 755 "$PKG/DEBIAN/postinst" "$PKG/DEBIAN/postrm"

# Same permissions whatever the umask of the person building.
chmod 644 "$PKG/DEBIAN/control"
find "$PKG" -type d -exec chmod 755 {} +

# ---- build ----------------------------------------------------------------
mkdir -p "$OUT"
DEB="$OUT/${NAME}_${VERSION}_${ARCH}.deb"
dpkg-deb --root-owner-group --build "$PKG" "$DEB" >/dev/null
echo "Built $DEB ($(du -k "$DEB" | cut -f1) KB, needs glibc $GLIBC or newer)"
