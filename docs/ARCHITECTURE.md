# Architecture

## Three programs, one set of rules

| Program | Where | What it does |
|---|---|---|
| **Windows app** | the main folder (crate `kannada_ime`) | Tray icon, global keyboard hook, injects the typed text with `SendInput` |
| **Linux input method** | `ibus/` (crate `kannada-vedic-ibus`) | An IBus engine: the word being typed is underlined (preedit) and committed when it ends |
| **Web typer** | `tools/web_typer_template.html` → `tools/build_web.py` → `docs/index.html` | The same rules in JavaScript, one self-contained page for computers, phones and tablets |

`src/engine.rs`, `src/mapping.rs` and `src/settings.rs` are compiled into **both Rust programs**
(`ibus/src/main.rs` pulls them in with `#[path = "../../src/…"]`), so Windows and Linux cannot
disagree about what a key sequence means. The web typer has its own JavaScript copy of the rules,
kept in step by hand and covered by its own browser tests; there is no automatic comparison with the
Rust engine.

## Windows: threads and data flow

```mermaid
flowchart LR
  subgraph HookThread["Hook thread (own Win32 message loop)"]
    K[Physical keypress] --> F{Injected by us?}
    F -- yes --> P1[Pass through]
    F -- no --> H{Ctrl+Shift+K?}
    H -- yes --> T[AppState.toggle + epoch++] --> N[on_hotkey]
    H -- no --> A{Engine ON?}
    A -- no --> P2[Pass through]
    A -- yes --> V[engine.set_vedic + set_digits from AppState]
    V --> M{Modifier / Ctrl / Alt / Win?}
    M -- "Shift/Caps/Ctrl/Alt/AltGr/Win alone" --> P3[Pass, keep word]
    M -- "shortcut (AltGr is not one)" --> R1[engine.reset, pass]
    M -- no --> C[Resolve char from layout; grave and circumflex dead keys count as break and Udatta keys]
    C --> E[Engine.on_char / on_backspace]
    E -- Pass --> P4[Pass through]
    E -- "Consumed(Edit)" --> I[Injector.apply: N x Backspace + Unicode] --> S[Swallow physical key]
  end
  N -- EventLoopProxy --> UI
  HookThread -. "hook could not start" .-> UI
  subgraph UIThread["Main thread (tao event loop)"]
    UI[UserEvent] --> TR[Update tray icon + tooltip + check mark]
    UI --> TO[Toast via notify-rust, spawned thread]
    MENU[Tray menu click] --> UI
    UI --> SET[settings.rs: Vedic mode, Kannada digits, update check, saved as a text file]
  end
  subgraph UpdateThread["Update check (short-lived thread)"]
    CURL[system curl asks GitHub for the latest release tag] --> CMP[update.rs compares version numbers]
  end
  CMP -- EventLoopProxy --> UI
```

Two timers also live on the hook thread (since 0.5.1): one restores the clipboard after a paste
(clipboard mode only), and a watchdog reinstalls the hooks if Windows silently removed them.
A focus-change event also ends the current word.

## Linux: the IBus engine

`ibus-daemon` runs its own private D-Bus. It starts `kannada-vedic-ibus --ibus` (named in the component
file `/usr/share/ibus/component/kannada-vedic.xml`), which connects to that bus, offers the engine
`kannada-vedic`, and answers calls on it.

```mermaid
flowchart LR
  subgraph Daemon["ibus-daemon"]
    KEY["ProcessKeyEvent (keyval, state)"]
    FOC["FocusIn / FocusOut / Reset / Enable / Disable"]
    CLK["PropertyActivate (panel menu click)"]
  end
  subgraph Engine["kannada-vedic-ibus --ibus"]
    SVC["service.rs: D-Bus objects, one engine object per CreateEngine call"]
    HND["handler.rs: key rules, no D-Bus"]
    ENG["engine.rs: shared engine"]
    WIR["wire.rs: IBusText, IBusProperty, IBusPropList"]
    STO["store.rs: saves Vedic mode and digits"]
  end
  KEY --> SVC
  FOC --> SVC
  CLK --> SVC
  SVC --> HND
  HND --> ENG
  ENG --> HND
  HND -- "Commit / Preedit / Typing" --> SVC
  SVC --> WIR
  WIR -- "CommitText, UpdatePreeditText, HidePreeditText, RegisterProperties, UpdateProperty" --> Daemon
  SVC --> STO
```

What the engine does with each event (`ibus/src/handler.rs`, tested without IBus):

| Event | Action |
|---|---|
| Key release | Not ours, passes on |
| Ctrl+Shift+K | Commit the word, switch typing on or off (shared by all windows) |
| Shift, Ctrl, Alt, AltGr, Caps and other modifiers alone | Pass on, word kept |
| Ctrl / Alt / Super / Meta + key | Commit the word, pass on (AltGr is not a shortcut: `AltGr+ß` types `\`) |
| Backspace | `engine.on_backspace`; with no word in progress the application deletes |
| Printable keys, numpad, the German grave and circumflex dead keys | `engine.on_char`; Caps Lock is ignored |
| Any other key (Enter, Tab, arrows, F-keys, other dead keys) | Commit the word, pass on |
| FocusIn | Re-read `settings.txt`, show the panel menu again |
| FocusOut, Disable | Commit the word |
| Reset, Enable | Discard the word |
| PropertyActivate | Switch typing, Vedic mode or digits; Vedic mode and digits are written to `settings.txt` (other lines are kept) |

After every key the engine hands IBus, in this order: text that left the word (`CommitText`), then the
word still in progress (`UpdatePreeditText` with a single underline) or `HidePreeditText`.

**Known limit.** IBus does not deliver text committed after a window has lost focus. A word that is
still underlined is therefore lost when its window loses focus (Alt+Tab, opening the IBus menu).
Finished text is never affected. The README tells users to finish the word with Space first.

**Package.** `linux/build_deb.sh` builds `kannada-vedic-ibus_<version>_amd64.deb` from the release
binary: the program in `/usr/lib/kannada-vedic-ibus/` (a path without spaces, the safe choice for the component file's `<exec>` line), the
component file, the icon, the Arkavathi font, the Writer template and its helper
(`kannada-vedic-writer-template`), `kannada-vedic-diagnose`, and the licences. The version comes from
`ibus/Cargo.toml`, the script checks that the binary has the same version, and it refuses a binary that
needs a library the package does not depend on.

## Engine pipeline (pure, `engine.rs`)

```
key ──► buf (roman word) ──► render(buf) ──► new Unicode
                                   │
              shown (on screen) ───┴──► diff by common code-point prefix
                                              │
                                  Edit { backspaces, text } ──► Windows injector
                                  preedit() + take_committed() ──► IBus engine
```

The engine keeps the roman keys of the word being typed (`buf`) and the Unicode shown for it
(`shown`). On every key it re-renders the whole buffer, so every multi-key combination falls out for
free. The Windows app uses the `Edit` (a few backspaces plus text). The Linux engine ignores the
`Edit` and uses `preedit()` (the word in progress), `take_committed()` (text that left the word during
the last key) and `flush()` (end the word and return everything owed).

`render` is a greedy longest-match tokenizer (`mapping.rs`) with a tiny state
machine:

```
 consonant ──► cluster + ್            (pending virama)
 vowel     ──► pending? replace ್ by matra (or drop it for 'a') : independent vowel
 M / H     ──► bare consonant: drop pending ್, append ಂ / ಃ   (kM = ಕಂ, full letter)
               after a break key: keep ್, append ಂ / ಃ         (k`M = ಕ್ಂ, half letter)
               g`M with Vedic mode on: ga + ್ replaced by U+A8F3
               nothing to sit on (start of a word, after ಽ ೱ ೲ): the keys stay literal
 accent    ──► (Vedic mode only) attachable? drop pending ್, append mark : literal char
 `         ──► break (no output; next vowel independent; a repeated ` is ignored);
               at the start of a word: a real backtick
 unknown   ──► literal (partial tokens such as "R" until "RRi" completes)
```

### Long words

The buffer holds at most `MAX_BUFFER` (48) keys. When a word grows past that, `make_room` commits the
oldest *finished* syllables and drops them from the buffer, while what stays renders exactly as before.
A cut is only used where nothing that follows can reach back into the committed text: no virama waiting
to be replaced, no break key waiting for the next token, no Vedic marks at the end, and far enough
from the end that a longer token (`R` becoming `RRi`) cannot change it. If a buffer has no such cut
(48 bare consonants), the word is committed whole and a new one starts. Backspace can undo at most the
keys still in the buffer. The tests compare typing key by key with rendering the whole word at once, for
random inputs up to 200 keys, in both the Windows and the IBus model.

## Typing-buffer state diagram

```mermaid
stateDiagram-v2
  [*] --> Idle
  Idle --> Word: phonetic key
  Word --> Word: phonetic key / backspace=undo keystroke
  Word --> Word: accent key (only if last unit is Kannada), attach combining mark
  Word --> Word: more than 48 keys, oldest finished syllables are committed
  Word --> Idle: space, Enter, arrows, mouse click, Ctrl/Alt/Win, focus change, unmapped key, ON/OFF flip
  Word --> Idle: Backspace on a 1-key buffer
```

## Vedic accent attachment

Accents are appended after the last emitted code point of the current unit:

```
ಕ + ್ + ಷ + ೇ  + U+0951      kShE'   (accent after the vowel sign of a conjunct)
ಅ ಗ ್ ನ ಿ    + U+0951      agni'
ಕ            + U+0951      k'      (no vowel typed: inherent a implied, virama dropped)
ಕ            + U+1CDA      ka^^    (second ^ replaces the U+0951 shown by the first)
```

Because the whole buffer is re-rendered on every key, an accent never corrupts
the buffer: later letters simply continue after it (`a'ka` → ಅ॑ಕ). The buffer is
**not** flushed by an accent or by `M`/`H`: Backspace removes just that key.

### Canonical output order

```
base consonant → matra → anusvara / visarga → Vedic marks (ascending combining class)
  ಕ              ಿ        ಂ                    ॒ (U+0952, ccc 220) then ॑ (U+0951, ccc 230)
```

`ka'M` and `kaM'` both render `ಕ ಂ ॑`: when `M` arrives after an accent the
renderer inserts it *before* the trailing marks (one backspace + retype on screen),
and `sort_trailing_marks` orders stacked marks by class. The result is already
NFC/NFD-stable. Rationale (spacing anusvara vs. non-spacing accents) is in the
header comment of `src/engine.rs`.

### Windows loop guard

```
SendInput(our edit) ──► WH_KEYBOARD_LL ──► is_injected(flags, extra)?  (hook/filter.rs)
                                             yes → CallNextHookEx, engine untouched
                                             no  → engine
```

## Web typer

One HTML file, built by `tools/build_web.py` from the template. The script embeds the font as base64
(`__FONT__`), puts the version from `Cargo.toml` into the page (`__VERSION__`), adds the head (viewport,
theme colour), writes LF line endings, and CI rebuilds it and fails if `docs/index.html` is not
the committed copy.

The layout is decided by media queries on **width, touch and height**, never by device brand:

| Condition | Layout |
|---|---|
| 601 px and wider | Full labels, side-by-side sections, live inspector |
| Up to 600 px | One column, short switch labels (`Vedic`, `೧೨೩`, `ಕನ್ನಡ`), Clear / Copy / Save in one row, inspector hidden, reference closed, About & credits stacked |
| Touch screen (`pointer: coarse`) | 44 px targets, no resize handle, selects at 16 px (no zoom in Safari) |
| Mouse (`hover: hover`) | Hover highlights, Ctrl+Shift+K hint |
| Touch, landscape, under 520 px high | Compact header with the switches; with the keyboard open (`:has(#ta:focus)`) only the typing box is shown |

The head asks the browser to shrink the page when the on-screen keyboard opens
(`interactive-widget=resizes-content`; browsers that do not know it ignore it), to use the notch area
(`viewport-fit=cover`, with `env(safe-area-inset-*)` padding) and to colour the address bar.

Typing uses `beforeinput` events: a single character goes through the engine; a composition (phone
keyboard with word suggestions), a paste or anything longer ends the word and is left alone, with a hint
for composition. Edits use `execCommand("insertText")` so the browser's own undo keeps working.

## Known cross-application fragility

* **Backspace granularity (Windows).** The engine erases by *code point*. Most Win32,
  Chromium and GTK fields do the same for Kannada; a few (some rich editors)
  delete whole grapheme clusters, which would over-delete. If you hit one, use
  `--inject clipboard` for that session or file the app as an exception. The full fix would be a
  real Windows input method (TSF); the Linux engine does not have this problem because the word is
  preedit that IBus owns.
* **Synthetic Unicode (Windows).** Apps that read raw scan codes (some games, remote
  desktop clients, certain terminals) ignore `KEYEVENTF_UNICODE`.
* **UIPI (Windows).** Elevated windows ignore a non-elevated hook.
* **Focus change (Linux).** An unfinished word is lost when its window loses focus (see above).
* **Phone keyboards (web).** With word suggestions on, text arrives as a composition and is not converted.
