# Kannada Vedic IME

**Type Kannada with Vedic accents using plain English letters, in any app.** A tiny Windows tray program,
a Linux input method (IBus) and a web typer that works on phones too. Free, open source, no account, and nothing leaves your computer.

<!-- SCREENSHOT: replace this line with a picture or GIF of the web typer showing a Vedic word and the live inspector.
     Example: ![The web typer showing agni'mILE'](docs/screenshot.png) -->

```
namaste → ನಮಸ್ತೆ      kannaDa → ಕನ್ನಡ      saMskRRita → ಸಂಸ್ಕೃತ      agni'mILE' → ಅಗ್ನಿ॑ಮೀಳೇ॑
```

**Who it is for:** people who type Vedic Kannada (Rigveda, Taittiriya Yajurveda and similar texts) and want
real Unicode, so the text can be copied anywhere. It follows the Baraha style of typing, so it is quick to learn
if you know Baraha.

**Try it now, nothing to install:** <https://fellowshipofhogwarts.github.io/kannada-vedic-ime/>

## Quick start

**Windows**
1. Download `kannada-vedic-ime-vX.Y.Z-windows.zip` from [Releases](../../releases) and unzip it.
2. Double-click `Arkavathi.ttf` and click Install. (Upgrading from 0.4? Uninstall the old font **Kaveri** first. Arkavathi is its new name.)
3. Double-click `kannada_ime.exe`. A tray icon appears near the clock.
4. In Word, a browser or VS Code choose the font **Arkavathi** and type `namaste `. `Ctrl+Shift+K` switches Kannada typing on and off.

Windows may warn "Windows protected your PC" because the program is not signed. Click *More info*, then *Run anyway*, for a copy
from this page only.

**Linux (Linux Mint 22 or Ubuntu 24.04 or newer, 64-bit)**
1. Download `kannada-vedic-ibus_X.Y.Z_amd64.deb` from [Releases](../../releases).
2. `sudo apt install ./kannada-vedic-ibus_X.Y.Z_amd64.deb` (a note that `_apt` cannot read your Downloads folder is harmless).
3. `ibus restart`, then add *Kannada Vedic* in `ibus-setup` (Input Method, Add, Kannada) and switch to it with Super+Space.

The package installs the engine, the Arkavathi font and a LibreOffice Writer template. Details, limits and removal: [`linux/README-LINUX.md`](linux/README-LINUX.md).

**Web**: open the typer above, on a computer, phone or tablet. The same typing rules run in your browser.

## Typing reference

Capital letters are the aspirates and the retroflexes. Consonants stay half (ಕ್) until a vowel arrives; `a` completes them (ಕ).

| | Keys |
|---|---|
| **Vowels** ಸ್ವರಗಳು | `a` ಅ · `aa`/`A` ಆ · `i` ಇ · `ii`/`I`/`ee` ಈ · `u` ಉ · `uu`/`U`/`oo` ಊ · `RRi`/`Ru` ಋ · `RRI`/`RU` ೠ · `:l` ಌ · `:L` ೡ · `e` ಎ · `E` ಏ · `ai` ಐ · `o` ಒ · `O` ಓ · `au` ಔ |
| **Yogavahas** ಯೋಗವಾಹಿಗಳು | `M` ಂ · `H` ಃ · `:M` ಁ |
| **Varga** ವರ್ಗೀಯ ವ್ಯಂಜನಗಳು | `k K g G :g` ಕ ಖ ಗ ಘ ಙ · `c C j J :j` ಚ ಛ ಜ ಝ ಞ · `T TH D DH N` ಟ ಠ ಡ ಢ ಣ · `t th d dh n` ತ ಥ ದ ಧ ನ · `p P b B m` ಪ ಫ ಬ ಭ ಮ |
| **Non-varga** ಅವರ್ಗೀಯ ವ್ಯಂಜನಗಳು | `y r l v S Sh s h L` ಯ ರ ಲ ವ ಶ ಷ ಸ ಹ ಳ |
| **Other letters** ಇತರ ಅಕ್ಷರಗಳು | `x` ಕ್ಷ · `jn` ಜ್ಞ · `zh` ೞ · `f` ಫ಼ · `Q` after a consonant = nukta (`jQa` ಜ಼) |
| **Signs** ಚಿಹ್ನೆಗಳು | `Z` ಽ (`ZZ` ಽಽ) · `:h` ೱ · `:H` ೲ |
| **Vedic accents** ವೈದಿಕ ಸ್ವರಗಳು | `'` or `^` upper bar · `_` or `\` lower bar · `"` or `^^` double bar · `` g`M `` ꣳ |
| **Digits** ಅಂಕಿಗಳು | the number keys type ೦ ೧ ೨ … ೯ (tray switch for 0-9) |

The older spellings (`kh gh jh Th Dh ph bh sh`) still work. `th` and `dh` stay ಥ and ಧ.

**Useful rules**
* Type an accent right after its syllable: `ka'` ಕ॑, `ka_` ಕ॒, `ka"` ಕ᳚. Whatever order you type marks in, the text is stored as letter, vowel sign, anusvara, Vedic mark (`ka'M` and `kaM'` are the same).
* `M` is the anusvara; lowercase `m` stays ಮ, so `namaste` and `amma` work. `kM` gives ಕಂ. The break key `` ` `` keeps the half letter: `` k`M `` ಕ್ಂ, `` c`H `` ಚ್ಃ, and stops letters from merging (`` s`ha `` ಸ್ಹ, not ಶ).
* **Vedic mode** (tray menu on Windows, IBus panel menu on Linux, a switch on the web page) turns the accent keys and ꣳ on or off. Off, quotes and apostrophes type normally.
* `M`, `H` and `:M` need a letter before them; at the start of a word they type themselves. A backtick at the start of a word types a backtick.
* Backspace removes the last keystroke of the current word, not the last letter. Space, Enter, arrows and clicks end the word.
* On a German keyboard, Shift + `´` is the break key and `^` is the upper bar, with no Space needed.

The tray menu (Windows) and the web page open a full quick reference that is generated from the same tables the engine uses.

## How it works

Every key you press is added to a small buffer holding the roman letters of the current word. The engine re-renders
the whole buffer into Kannada from scratch and replaces only what changed, usually with zero or one backspace.
Because it starts over each time, combinations such as `k`, `ka`, `kaa`, `kh` or `ka'` need no special cases.
On Windows a low-level keyboard hook sees the key, the engine decides, and the program types the Unicode text.
On Linux the same engine runs inside an IBus input method: the word is shown underlined in the application and committed when you press Space.
Words longer than 48 keys simply continue (the oldest finished syllables are handed over early).

## Technical details

* **Tables** (`src/mapping.rs`): vowels, consonants, signs, stand-alone characters and accents. They drive the engine and the quick reference.
* **Engine** (`src/engine.rs`): greedy longest match over tokens of up to three characters, then output ordering by Unicode combining class (U+0952 = 220 before U+0951 and U+1CDA = 230), so the text is already NFC/NFD-stable. The engine is pure logic with no OS calls. Windows uses its edits (backspaces plus text); Linux uses its live word and the text that leaves it.
* **Accents** are Unicode marks from the Devanagari and Vedic Extensions blocks (U+0951, U+0952, U+1CDA, and U+A8F3 for the āgama anusvāra). The font must position them. See `TYPOGRAPHY.md`.
* **Windows** (`src/hook/win.rs`): `WH_KEYBOARD_LL` hook; own `SendInput` events carry `LLKHF_INJECTED` and are skipped so the program never reads its own typing. Keys are resolved through the active layout, so AltGr and the German dead keys work.
* **Linux** (`ibus/`): an IBus engine in Rust that talks to `ibus-daemon` over D-Bus (`zbus`, no GObject or C). It compiles `src/engine.rs`, `src/mapping.rs` and `src/settings.rs` directly, so Windows and Linux cannot disagree about what a key sequence means. The package is built by `linux/build_deb.sh` (`amd64`, depends on `ibus` and `fontconfig` only).
* **Font Arkavathi**: Goda 1.0.5 with taller Vedic bars and Devanagari-script mark positioning, renamed because "Goda" is a Reserved Font Name. See `fonts/` and `docs/Arkavathi.pdf`.
* **Web typer** (`docs/index.html`): one self-contained file with the font embedded and no outside requests, built by `tools/build_web.py` from `tools/web_typer_template.html` (the version comes from `Cargo.toml`). It has its own JavaScript copy of the typing rules and one responsive layout: it adapts to the screen width, touch and height, not to the brand of the device.
* More: `docs/ARCHITECTURE.md`.

## Build and configure

Windows app (the main folder is the Windows crate; build it on Windows):

```powershell
cargo test
cargo build --release          # target\release\kannada_ime.exe
cargo run -- --translit "agni'mILE'"   # check the mapping without any hooks
```

Needs Rust 1.89 or newer and the MSVC Build Tools. Options: `kannada_ime [--off] [--inject unicode|clipboard] [--translit TEXT] [--cleanup] [--version]`.
Use `--inject clipboard` if text appears garbled in some app. `--cleanup` removes the settings, the registry entry and the temp files the program created (exit the program first).
Windows autostart: put a shortcut in `shell:startup`.

Web typer: `python tools/build_web.py` builds `docs/index.html`; `python tests/web/test_web.py` runs the browser tests
(`pip install playwright` and `playwright install chromium` once).

Linux input method (run `cargo` **inside `ibus/`**; the main folder needs Windows or the GTK development packages):

```bash
cd ibus
cargo test
cargo build --release
./target/release/kannada-vedic-ibus --selftest   # checks typing without IBus
cd .. && bash linux/build_deb.sh                 # dist/kannada-vedic-ibus_<version>_amd64.deb
bash ibus/tools/dev_register.sh                  # try a build without the package
```

Settings are a small text file: `%APPDATA%\KannadaIME\settings.txt` on Windows and `~/.config/kannada-ime/settings.txt` on Linux
(`vedic`, `kannada_digits`, `update_check`; 1 = on, 0 = off). A line the program does not understand keeps the default and is
reported once. Windows and Linux share this file format. Rebuild the web page with `python tools/build_web.py` after changing the template or `Cargo.toml`.

**Privacy:** No data is collected. Typing stays on your computer. The only network call is the optional update check to GitHub, which you can switch off in the tray.

## Limitations

* Windows asks for an unsigned-program confirmation (SmartScreen) on first run.
* Programs running as administrator ignore a normal program's keyboard hook. Run `kannada_ime` as administrator for those windows.
* `Ctrl+Shift+K` is taken system-wide while the program runs (it is also a Firefox shortcut).
* Right after a mapped letter, `'` is an accent. For English contractions, switch Vedic mode or typing off.
* On a German keyboard only the grave and circumflex dead keys are handled; other dead keys keep their usual behaviour.
* Accents show correctly only in a font that carries them. Use Arkavathi, or any font with U+0951, U+0952 and U+1CDA. Notepad does not position them; use a browser, Word, LibreOffice or VS Code.
* Toast pop-ups may still say "Windows PowerShell" instead of "Kannada IME" on some systems.
* Linux: tested on Linux Mint 22 XFCE (X11, IBus 1.5.29, US keyboard) with LibreOffice Writer. Wayland, other desktops and Ubuntu 22.04 or Mint 21 (the package needs a newer system) are untested.
* Linux: a word that is still underlined is lost when its window loses focus (for example Alt+Tab or opening the IBus menu), because IBus does not deliver text after that. Finish the word with Space first. Change Vedic mode or digits between words.
* There is no macOS or mobile app. The web typer works on phones and tablets (layout and typing tested in Chrome on Android; Firefox and Safari have not been tested by the author). Phone keyboards with word suggestions may stop letters from converting: turn suggestions off for the page, or use "Convert text". On an iPhone, Safari may show the Devanagari preview as boxes.

## Possible future features

* Devanagari typing mode
* A "Start with Windows" checkbox in the tray menu
* A Windows installer (installs the font, adds a Start Menu entry, uninstalls cleanly, and fixes the toast name)
* Code signing, once the project is eligible
* An offline web typer you can add to your home screen
* Wayland support and a package for older Linux releases (Ubuntu 22.04, Mint 21)
* A real Windows input method (TSF), which would also remove the "wrong number of backspaces" risk in apps that edit your text behind its back

## Status

| Part | State |
|---|---|
| Typing engine (`mapping.rs`, `engine.rs`, `guide.rs`, `state.rs`, `settings.rs`, `update.rs`) | Automated tests pass; output is NFC/NFD-stable on thousands of random inputs |
| Windows hook, tray, injector | Used by hand on one Windows PC. CI builds and tests them on Windows |
| Linux input method | Same engine as Windows. Automated tests and a typing self-test in CI; hand-tested on one machine (Mint 22 XFCE) |
| Web typer | Layout and typing checked in desktop Chromium (phone, tablet and desktop sizes) and by hand in Chrome on Android; a typing fuzz test and accessibility checks were run on the page |
| Vedic conventions | Check output against your own printed edition before you rely on it for recitation or publishing, and open an issue if a sign or accent is wrong |

## How this was made

This project was vibe coded extensively with [Claude](https://claude.ai) (Anthropic). Shashank Koundinya Banavathi Rajashekara
set the goals, chose the typing scheme and the Vedic conventions, tested every version and decided what to keep. Claude wrote most
of the code, tests, web typer, font script and documentation. It has not had a professional code or security review. The program
reads all keystrokes while it is switched on, so read `src/hook/` if that matters to you.

## Licence and credits

* **Code:** MIT OR Apache-2.0, your choice (`LICENSE-MIT`, `LICENSE-APACHE`).
* **Font (`fonts/Arkavathi.ttf`):** SIL Open Font License 1.1 (`fonts/OFL.txt`). A modified copy of Goda by Venkatesh (Copyright 2014 Parankusacar Institute of Vedic Studies, Reserved Font Name "Goda"), which is based on earlier work from 2002 by the Indian Institute of Science. The credit for the letterforms belongs to those authors.
* Typing scheme inspired by Baraha. Code, tests and docs written with Claude, directed and tested by the project author.
