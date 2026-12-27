# Kannada Vedic for Linux

An IBus input method for Linux Mint and Ubuntu: type Kannada with English letters
(Baraha style), including the Vedic accent marks. It runs the same typing engine as the
Windows app, so the same keys give the same text.

**Tested on:** Linux Mint 22 XFCE (X11, IBus 1.5.29) with LibreOffice Writer.
Other IBus desktops and Wayland are untested. Please report what you find.

## Install

Needs Linux Mint 22 or Ubuntu 24.04 (or newer), 64-bit Intel/AMD.

1. Download `kannada-vedic-ibus_<version>_amd64.deb` from the Releases page.
2. `sudo apt install ./kannada-vedic-ibus_<version>_amd64.deb`
   (If `apt` says "Download is performed unsandboxed as root ... `_apt` ... Permission denied",
   that is only a notice: `apt` cannot read a file in your home folder as its restricted user,
   and installs it as root instead. Copying the file to `/tmp` first avoids the notice.)
3. `ibus restart`
4. `ibus-setup`, tab *Input Method*, *Add*, *Kannada*, *Kannada Vedic*.
   Switch input methods with **Super+Space**. (Not listed? Log out and in once.)
5. Type `namaste` and press Space: ನಮಸ್ತೆ. While you type, the word is underlined;
   Space, Enter or punctuation finishes it.

The package also installs the Arkavathi font (needed to *see* the Vedic marks) and a
LibreOffice Writer template. In Writer, run `kannada-vedic-writer-template` once, then
*File > New > Templates > My Templates > Kannada-Vedic-Writer*. The template sets Arkavathi
for Western, Asian **and** complex text; Writer needs all three.

## Keys and switches

Typing rules are the same as in the Windows app: see the quick reference in the web typer.

- **Ctrl+Shift+K** switches Kannada typing on and off (same as on Windows).
- The **IBus panel menu** (shown while Kannada Vedic is the active input method) has three
  switches: *Kannada typing*, *Vedic mode* and *Kannada digits*. Vedic mode and digits are
  remembered in `~/.config/kannada-ime/settings.txt` (`vedic=1`, `kannada_digits=1`),
  the same file the Windows app uses.
- ``g`M`` gives the single sign ꣳ, as on Windows. `M`, `H` and a backtick at the start of a word
  type themselves.

## Known limits

- **Finish the word with Space before you switch windows or open the IBus menu.** A word that
  is still underlined is lost when its window loses focus (IBus does not deliver text after that).
  Finished text is never affected.
- Change *Vedic mode* or *Kannada digits* between words, not in the middle of one.
- Only X11 has been tested.

## If something looks wrong

- A mark in the wrong place or a box: check the font with `fc-list | grep -i arkavathi`.
  You should see exactly one Arkavathi and no Kaveri (the old name; remove it). A copy you
  installed by hand in `~/.local/share/fonts` next to the package's copy can confuse LibreOffice:
  delete the hand-installed one and run `fc-cache -f`. Also set the font to Arkavathi in your editor.
- The engine is not listed after the install: run `ibus restart` and wait a few seconds;
  `ibus list-engine | grep -i vedic` should print `kannada-vedic`.
- Run `kannada-vedic-diagnose` and attach its output to a bug report.
  The log is `~/.cache/kannada-ime/ibus.log`. It records events only, never what you type.

## Remove

`sudo apt remove kannada-vedic-ibus`. Your settings and log stay in your home folder
(`~/.config/kannada-ime/`, `~/.cache/kannada-ime/`).

## For developers

- `ibus/` is the engine (Rust, pure-Rust D-Bus via `zbus`). It compiles `src/engine.rs`,
  `src/mapping.rs` and `src/settings.rs` of the Windows app directly: one engine, two front ends.
- Run `cargo` **inside `ibus/`**. The main folder is the Windows app and needs GTK development
  packages on Linux.
- Test: `cd ibus && cargo test && cargo build --release && ./target/release/kannada-vedic-ibus --selftest`.
- Try a build without a package: `bash ibus/tools/dev_register.sh`; undo it with
  `bash ibus/tools/dev_unregister.sh`. (Not together with the installed package; both scripts refuse.)
- Build the package: `cargo build --release --locked --manifest-path ibus/Cargo.toml`, then
  `bash linux/build_deb.sh` (needs `dpkg-deb`). The version comes from `ibus/Cargo.toml`.
- A release tag `vX.Y.Z` must match `Cargo.toml` and `ibus/Cargo.toml`; the release workflow checks it.
- Design notes: `docs/ARCHITECTURE.md`.

## Licences

Program: MIT OR Apache-2.0. Font Arkavathi: a modified version of Goda by Venkatesh,
SIL Open Font License 1.1 (`/usr/share/kannada-vedic-ibus/OFL.txt`).
Goda is Copyright 2014 Parankusacar Institute of Vedic Studies, with Reserved Font Name "Goda",
based on earlier work Copyright 2002 Indian Institute of Science.
Modifications Copyright 2026 Shashank Koundinya Banavathi Rajashekara.
