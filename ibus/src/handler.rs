//! handler.rs — turns IBus key events into "commit this text" / "show this
//! preedit". No D-Bus in here, so everything can be tested on any machine.
//!
//! The rules are the ones of the Windows app (same engine); only the plumbing
//! differs. IBus gives us a key as `(keyval, state)`:
//!
//! * key releases and bare modifier keys are not ours;
//! * Ctrl / Alt / Super / Meta + key is a shortcut: the word is committed and
//!   the key goes on to the application (AltGr is *not* a shortcut: German
//!   `AltGr+ß` = `\` is how the lower accent bar is typed);
//! * Caps Lock is ignored, as on Windows (the keysym arrives with the case
//!   already swapped);
//! * Ctrl+Shift+K switches typing on and off, for all windows of this session.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use crate::engine::{Engine, Outcome};

// X11 / GDK keysyms.
const KEY_BACKSPACE: u32 = 0xFF08;
const KEY_SHIFT_L: u32 = 0xFFE1; // … up to Hyper_R: Shift, Control, Caps, Meta, Alt, Super, Hyper
const KEY_HYPER_R: u32 = 0xFFEE;
const KEY_NUM_LOCK: u32 = 0xFF7F;
const KEY_ISO_LEVEL3_SHIFT: u32 = 0xFE03; // AltGr on its own
const KEY_DEAD_GRAVE: u32 = 0xFE50; // German: Shift + acute key
const KEY_DEAD_CIRCUMFLEX: u32 = 0xFE52; // German: the ^ key
const KEY_KP_0: u32 = 0xFFB0;
const KEY_KP_9: u32 = 0xFFB9;

// IBus modifier bits (same as GDK).
pub const SHIFT_MASK: u32 = 1 << 0;
pub const LOCK_MASK: u32 = 1 << 1; // Caps Lock
pub const CONTROL_MASK: u32 = 1 << 2;
pub const MOD1_MASK: u32 = 1 << 3; // Alt
const SUPER_MASK: u32 = 1 << 26;
const HYPER_MASK: u32 = 1 << 27;
const META_MASK: u32 = 1 << 28;
pub const RELEASE_MASK: u32 = 1 << 30;
const SHORTCUT_MASK: u32 = CONTROL_MASK | MOD1_MASK | SUPER_MASK | HYPER_MASK | META_MASK;

/// What the engine asks IBus to do, in order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Out {
    /// Insert this text in the application.
    Commit(String),
    /// Show this as the underlined word in progress; empty text hides it.
    Preedit(String),
    /// Typing was switched on (true) or off (false): the panel item follows.
    Typing(bool),
}

pub struct Handler {
    engine: Engine,
    vedic: bool,
    digits: bool,
    /// Typing switched on (Ctrl+Shift+K or the panel). Shared by every engine
    /// instance, so the switch works the same in all windows.
    typing: Arc<AtomicBool>,
    /// Whether IBus is currently showing a preedit from us.
    preedit_shown: bool,
    out: Vec<Out>,
}

impl Handler {
    pub fn new(vedic: bool, digits: bool, typing: Arc<AtomicBool>) -> Self {
        let mut engine = Engine::new();
        engine.set_vedic(vedic);
        engine.set_digits(digits);
        Self {
            engine,
            vedic,
            digits,
            typing,
            preedit_shown: false,
            out: Vec::new(),
        }
    }

    pub fn vedic(&self) -> bool {
        self.vedic
    }

    pub fn digits(&self) -> bool {
        self.digits
    }

    pub fn typing_on(&self) -> bool {
        self.typing.load(Ordering::Relaxed)
    }

    /// Whether a word is being typed (for the log: never the text itself).
    pub fn has_word(&self) -> bool {
        !self.engine.preedit().is_empty()
    }

    /// The actions produced since the last call.
    pub fn take_out(&mut self) -> Vec<Out> {
        std::mem::take(&mut self.out)
    }

    /// Commit the word in progress (focus left, switched off, shortcut, …).
    pub fn flush(&mut self) {
        let text = self.engine.flush();
        if !text.is_empty() {
            self.out.push(Out::Commit(text));
        }
        self.hide_preedit();
    }

    /// Drop the word in progress without committing it (IBus `Reset`).
    pub fn discard(&mut self) {
        self.engine.reset();
        self.hide_preedit();
    }

    /// Vedic mode on/off. Ends the current word.
    pub fn set_vedic(&mut self, on: bool) {
        if self.vedic != on {
            self.flush();
            self.vedic = on;
            self.engine.set_vedic(on);
        }
    }

    /// Kannada / English digits. Ends the current word.
    pub fn set_digits(&mut self, on: bool) {
        if self.digits != on {
            self.flush();
            self.digits = on;
            self.engine.set_digits(on);
        }
    }

    /// Typing on/off (the panel item). Ends the current word and reports the
    /// change as [`Out::Typing`]; nothing happens if it is already so.
    pub fn set_typing(&mut self, on: bool) {
        if self.typing_on() != on {
            self.flush();
            self.typing.store(on, Ordering::Relaxed);
            self.out.push(Out::Typing(on));
        }
    }

    /// Ctrl+Shift+K.
    fn toggle_typing(&mut self) {
        let now_on = !self.typing_on();
        self.set_typing(now_on);
    }

    fn hide_preedit(&mut self) {
        if self.preedit_shown {
            self.out.push(Out::Preedit(String::new()));
            self.preedit_shown = false;
        }
    }

    /// After a key: what left the word is committed first, then the word that
    /// is still being typed is shown.
    fn sync(&mut self) {
        let done = self.engine.take_committed();
        if !done.is_empty() {
            self.out.push(Out::Commit(done));
        }
        if self.engine.preedit().is_empty() {
            self.hide_preedit();
        } else {
            self.out.push(Out::Preedit(self.engine.preedit().to_string()));
            self.preedit_shown = true;
        }
    }

    /// One key event. Returns true if the key is used up (IBus must not pass it
    /// on), false if the application should receive it.
    pub fn key(&mut self, keyval: u32, state: u32) -> bool {
        if state & RELEASE_MASK != 0 {
            return false;
        }
        if is_hotkey(keyval, state) {
            self.toggle_typing();
            return true;
        }
        if !self.typing_on() {
            return false;
        }
        if is_modifier_key(keyval) {
            return false; // Shift before a capital, AltGr before ß … never ends the word
        }
        if state & SHORTCUT_MASK != 0 {
            self.flush();
            return false;
        }
        if keyval == KEY_BACKSPACE {
            let consumed = matches!(self.engine.on_backspace(), Outcome::Consumed(_));
            self.sync();
            return consumed;
        }
        let Some(ch) = key_char(keyval, state) else {
            // Enter, Tab, arrows, Esc, F-keys, other dead keys …: finish the word.
            self.flush();
            return false;
        };
        let consumed = matches!(self.engine.on_char(ch), Outcome::Consumed(_));
        self.sync();
        consumed
    }
}

fn is_hotkey(keyval: u32, state: u32) -> bool {
    (keyval == 0x4B || keyval == 0x6B) // K or k
        && state & CONTROL_MASK != 0
        && state & SHIFT_MASK != 0
        && state & MOD1_MASK == 0
}

fn is_modifier_key(keyval: u32) -> bool {
    (KEY_SHIFT_L..=KEY_HYPER_R).contains(&keyval)
        || keyval == KEY_NUM_LOCK
        || keyval == KEY_ISO_LEVEL3_SHIFT
}

/// The character a key stands for, as the engine wants it.
fn key_char(keyval: u32, state: u32) -> Option<char> {
    let c = match keyval {
        0x20..=0x7E => char::from_u32(keyval)?,
        KEY_DEAD_GRAVE => '`',
        KEY_DEAD_CIRCUMFLEX => '^',
        KEY_KP_0..=KEY_KP_9 => char::from_u32('0' as u32 + (keyval - KEY_KP_0))?,
        _ => return None,
    };
    // Caps Lock is ignored: with it on, the keysym arrives with its case swapped
    // (a shifted key arrives in lower case), so swap it back.
    if state & LOCK_MASK != 0 && c.is_ascii_alphabetic() {
        Some(if c.is_ascii_lowercase() {
            c.to_ascii_uppercase()
        } else {
            c.to_ascii_lowercase()
        })
    } else {
        Some(c)
    }
}

/// A stand-in for the application: what the user would see. Used by the tests
/// and by `--selftest`.
#[derive(Default)]
pub struct FakeApp {
    pub text: String,
    pub preedit: String,
}

impl FakeApp {
    pub fn apply(&mut self, outs: Vec<Out>) {
        for o in outs {
            match o {
                Out::Commit(t) => self.text.push_str(&t),
                Out::Preedit(p) => self.preedit = p,
                Out::Typing(_) => {} // only the panel item cares
            }
        }
    }

    /// Press a key through the handler and show the result. A key that was not
    /// used up goes to the application (printable ones are inserted).
    pub fn press(&mut self, h: &mut Handler, keyval: u32, state: u32) -> bool {
        let consumed = h.key(keyval, state);
        self.apply(h.take_out());
        if !consumed && state & (RELEASE_MASK | CONTROL_MASK | MOD1_MASK) == 0 {
            if let (0x20..=0x7E, Some(c)) = (keyval, char::from_u32(keyval)) {
                self.text.push(c);
            }
        }
        consumed
    }

    pub fn type_str(&mut self, h: &mut Handler, s: &str) {
        for c in s.chars() {
            self.press(h, c as u32, 0);
        }
    }

    /// Everything visible: the text plus the underlined word.
    pub fn visible(&self) -> String {
        format!("{}{}", self.text, self.preedit)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::transliterate;

    fn handler() -> Handler {
        Handler::new(true, true, Arc::new(AtomicBool::new(true)))
    }

    const KS: &str = "\u{0C95}\u{0CCD}"; // ಕ್ : the bare consonant k

    fn none() -> Vec<Out> {
        Vec::new()
    }

    #[test]
    fn typing_shows_the_word_underlined_and_commits_it_on_space() {
        let mut h = handler();
        let mut app = FakeApp::default();
        app.type_str(&mut h, "namaste");
        assert_eq!(app.text, "");
        assert_eq!(app.preedit, "ನಮಸ್ತೆ");
        app.press(&mut h, 0x20, 0); // Space
        assert_eq!(app.text, "ನಮಸ್ತೆ ");
        assert_eq!(app.preedit, "");
    }

    #[test]
    fn commit_comes_before_the_hide_and_before_the_key() {
        let mut h = handler();
        for c in "ka".chars() {
            h.key(c as u32, 0);
        }
        h.take_out();
        assert!(!h.key(0x20, 0)); // Space is not ours
        assert_eq!(
            h.take_out(),
            vec![Out::Commit("ಕ".into()), Out::Preedit(String::new())]
        );
    }

    #[test]
    fn nothing_is_hidden_twice() {
        let mut h = handler();
        assert!(!h.key(0x20, 0)); // Space with no word
        assert_eq!(h.take_out(), none());
        h.flush();
        assert_eq!(h.take_out(), none());
    }

    #[test]
    fn releases_are_ignored() {
        let mut h = handler();
        assert!(!h.key('k' as u32, RELEASE_MASK));
        assert_eq!(h.take_out(), none());
    }

    #[test]
    fn backspace_undoes_one_key_then_passes() {
        let mut h = handler();
        for c in "ka".chars() {
            h.key(c as u32, 0);
        }
        h.take_out();
        assert!(h.key(KEY_BACKSPACE, 0)); // ka -> k
        assert_eq!(h.take_out(), vec![Out::Preedit(KS.into())]);
        assert!(h.key(KEY_BACKSPACE, 0)); // k -> nothing
        assert_eq!(h.take_out(), vec![Out::Preedit(String::new())]);
        assert!(!h.key(KEY_BACKSPACE, 0)); // empty: the application deletes
        assert_eq!(h.take_out(), none());
    }

    #[test]
    fn shortcuts_commit_the_word_and_pass() {
        let mut h = handler();
        let mut app = FakeApp::default();
        app.type_str(&mut h, "ka");
        assert!(!app.press(&mut h, 'c' as u32, CONTROL_MASK)); // Ctrl+C
        assert_eq!(app.text, "ಕ");
        assert_eq!(app.preedit, "");
    }

    #[test]
    fn bare_modifiers_and_altgr_do_not_end_the_word() {
        let mut h = handler();
        let mut app = FakeApp::default();
        app.type_str(&mut h, "ka");
        for sym in [0xFFE1, 0xFFE3, 0xFFE9, 0xFE03] {
            // Shift, Control, Alt, AltGr pressed on their own
            assert!(!h.key(sym, 0));
        }
        assert_eq!(h.take_out(), none());
        assert_eq!(app.preedit, "ಕ");
        // AltGr+ß = backslash: the lower accent bar attaches to the syllable.
        app.press(&mut h, '\\' as u32, 1 << 7); // Mod5 = AltGr
        assert_eq!(app.visible(), "ಕ\u{0952}");
    }

    #[test]
    fn caps_lock_is_ignored() {
        let mut plain = handler();
        plain.key('k' as u32, 0);
        let want = plain.take_out();
        let mut caps = handler();
        assert!(caps.key('K' as u32, LOCK_MASK)); // Caps Lock on: the keysym arrives as K
        assert_eq!(caps.take_out(), want);
        let mut caps_shift = handler();
        let mut shift = handler();
        shift.key('K' as u32, SHIFT_MASK);
        caps_shift.key('k' as u32, LOCK_MASK | SHIFT_MASK); // Shift cancels Caps
        assert_eq!(caps_shift.take_out(), shift.take_out());
    }

    #[test]
    fn digits_follow_the_setting_and_the_numpad_works() {
        let mut h = handler();
        let mut app = FakeApp::default();
        app.type_str(&mut h, "ka5");
        assert_eq!(app.visible(), "ಕ೫");
        app.press(&mut h, KEY_KP_0 + 7, 0); // keypad 7
        assert_eq!(app.visible(), "ಕ೫೭");
        let mut en = Handler::new(true, false, Arc::new(AtomicBool::new(true)));
        let mut app = FakeApp::default();
        app.type_str(&mut en, "ka5");
        assert_eq!(app.visible(), "ಕ5");
    }

    #[test]
    fn german_dead_keys_are_break_and_udatta() {
        let mut h = handler();
        let mut app = FakeApp::default();
        app.type_str(&mut h, "c");
        app.press(&mut h, KEY_DEAD_GRAVE, 0); // break key
        app.type_str(&mut h, "H");
        assert_eq!(app.visible(), "\u{0C9A}\u{0CCD}\u{0C83}"); // c`H = ಚ್ಃ
        let mut h = handler();
        let mut app = FakeApp::default();
        app.type_str(&mut h, "ka");
        app.press(&mut h, KEY_DEAD_CIRCUMFLEX, 0); // ^ = udatta
        assert_eq!(app.visible(), "ಕ\u{0951}");
    }

    #[test]
    fn other_keys_finish_the_word() {
        let mut h = handler();
        let mut app = FakeApp::default();
        app.type_str(&mut h, "ka");
        assert!(!app.press(&mut h, 0xFF0D, 0)); // Return
        assert_eq!(app.text, "ಕ");
        app.type_str(&mut h, "ka");
        assert!(!app.press(&mut h, 0xFF51, 0)); // Left arrow
        assert_eq!(app.text, "ಕಕ");
        app.type_str(&mut h, "ka");
        assert!(!app.press(&mut h, 0xFE51, 0)); // a dead acute: not ours
        assert_eq!(app.text, "ಕಕಕ");
    }

    #[test]
    fn ctrl_shift_k_switches_typing_off_and_on_for_everyone() {
        let typing = Arc::new(AtomicBool::new(true));
        let mut a = Handler::new(true, true, typing.clone());
        let mut b = Handler::new(true, true, typing.clone());
        let mut app = FakeApp::default();
        app.type_str(&mut a, "ka");
        assert!(a.key('K' as u32, CONTROL_MASK | SHIFT_MASK)); // the word is committed
        app.apply(a.take_out());
        assert_eq!(app.text, "ಕ");
        assert!(!a.typing_on() && !b.typing_on());
        assert!(!b.key('k' as u32, 0)); // off: keys pass untouched
        assert_eq!(b.take_out(), none());
        assert!(b.key('k' as u32, CONTROL_MASK | SHIFT_MASK));
        assert!(a.typing_on());
        assert!(a.key('k' as u32, 0));
    }

    #[test]
    fn the_hotkey_reports_the_new_state_for_the_panel() {
        let mut h = handler();
        assert!(h.key('K' as u32, CONTROL_MASK | SHIFT_MASK));
        assert_eq!(h.take_out(), vec![Out::Typing(false)]);
        assert!(h.key('K' as u32, CONTROL_MASK | SHIFT_MASK));
        assert_eq!(h.take_out(), vec![Out::Typing(true)]);
    }

    #[test]
    fn switching_typing_from_the_panel_commits_the_word_first() {
        let mut h = handler();
        let mut app = FakeApp::default();
        app.type_str(&mut h, "ka");
        h.set_typing(false);
        assert_eq!(
            h.take_out(),
            vec![
                Out::Commit("ಕ".into()),
                Out::Preedit(String::new()),
                Out::Typing(false)
            ]
        );
        h.set_typing(false); // already off: nothing to report
        assert_eq!(h.take_out(), none());
        assert!(!h.key('k' as u32, 0)); // off: keys pass untouched
        h.set_typing(true);
        assert_eq!(h.take_out(), vec![Out::Typing(true)]);
        assert!(h.key('k' as u32, 0));
    }

    #[test]
    fn settings_changes_end_the_word() {
        let mut h = handler();
        let mut app = FakeApp::default();
        app.type_str(&mut h, "ka");
        h.set_vedic(false);
        app.apply(h.take_out());
        assert_eq!(app.text, "ಕ");
        assert!(!h.vedic());
        // Off: the accent keys type normally.
        app.type_str(&mut h, "ka'");
        assert_eq!(app.visible(), "ಕಕ'");
        h.set_vedic(false); // unchanged: no flush
        assert_eq!(h.take_out(), none());
        h.set_digits(false);
        assert!(!h.digits());
    }

    #[test]
    fn reset_discards_the_word() {
        let mut h = handler();
        let mut app = FakeApp::default();
        app.type_str(&mut h, "ka");
        h.discard();
        app.apply(h.take_out());
        assert_eq!(app.visible(), "");
    }

    #[test]
    fn long_words_never_lose_text() {
        for word in ["ka".repeat(30) + "a", "namaskaaramu".repeat(6), "k".repeat(120)] {
            let mut h = handler();
            let mut app = FakeApp::default();
            app.type_str(&mut h, &word);
            h.flush();
            app.apply(h.take_out());
            assert_eq!(app.visible(), transliterate(&word), "word {word:?}");
        }
    }
}
