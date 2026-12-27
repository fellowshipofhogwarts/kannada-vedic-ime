//! inject.rs — turns an engine [`Edit`] into synthetic input in the focused window.
//!
//! Windows only (the Linux input method is an IBus engine and does not inject
//! keys). Two strategies, selectable with `--inject`:
//!
//! * **Unicode** (default): backspaces + the text as synthetic Unicode key
//!   events: `SendInput` with `KEYEVENTF_UNICODE`, one atomic batch, no
//!   clipboard involved.
//! * **Clipboard** (fallback for apps that ignore synthetic Unicode events):
//!   backspaces, then put the text on the clipboard and send Ctrl+V, then
//!   restore the previous *text* clipboard. Experimental: only *text* is saved
//!   and restored, so an image or copied files on the clipboard are lost, and
//!   clipboard-history tools (Win+V) record every syllable.
//!
//! ## Restoring the clipboard (0.5.1, fix C1)
//!
//! The injector runs *inside* the low-level keyboard hook. Windows delivers the
//! Ctrl+V we synthesise only after the hook has returned, so restoring the
//! user's clipboard right after sending it (as before 0.5.1) put the old text
//! back *before* the target app pasted: the app pasted the user's old text.
//!
//! So `apply` only sets the clipboard and sends Ctrl+V, and remembers the
//! user's original text. The platform layer calls [`Injector::restore_clipboard`]
//! later, from a timer, after the hook has returned. While a restore is pending,
//! further edits keep the *original* saved text (they never save our own
//! Kannada text by mistake).
//!
//! Platform specifics live behind the small [`Keys`] trait.

use crate::engine::Edit;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Mode {
    #[default]
    Unicode,
    Clipboard,
}

impl Mode {
    pub fn parse(s: &str) -> Option<Self> {
        match s.to_ascii_lowercase().as_str() {
            "unicode" => Some(Mode::Unicode),
            "clipboard" | "paste" => Some(Mode::Clipboard),
            _ => None,
        }
    }
}

/// Platform key synthesis. Every method must be fast and must tag its events so
/// the keyboard hook can recognise and ignore them.
pub trait Keys {
    /// Press-and-release Backspace `n` times.
    fn backspace(&mut self, n: usize);
    /// Press Ctrl+V.
    fn paste_chord(&mut self);
    /// Backspaces followed by `text` as Unicode key events, ideally as one batch.
    fn unicode(&mut self, backspaces: usize, text: &str);
}

pub struct Injector<K: Keys> {
    keys: K,
    mode: Mode,
    clipboard: Option<arboard::Clipboard>,
    /// A restore is due: the caller must call `restore_clipboard` later.
    restore_pending: bool,
    /// The user's own clipboard text, saved before our first paste.
    saved: Option<String>,
}

impl<K: Keys> Injector<K> {
    /// The caller must call [`Self::restore_clipboard`] after the target app has
    /// had time to paste (the Windows hook does it from a timer). The name is
    /// kept from 0.5.1, when it was the alternative to an immediate restore.
    #[cfg_attr(not(windows), allow(dead_code))]
    pub fn with_deferred_restore(keys: K, mode: Mode) -> Self {
        let clipboard = if mode == Mode::Clipboard {
            arboard::Clipboard::new().ok()
        } else {
            None
        };
        Self {
            keys,
            mode,
            clipboard,
            restore_pending: false,
            saved: None,
        }
    }

    pub fn apply(&mut self, edit: &Edit) {
        if edit.is_noop() {
            return;
        }
        match (self.mode, self.clipboard.as_mut()) {
            (Mode::Clipboard, Some(cb)) if !edit.text.is_empty() => {
                self.keys.backspace(edit.backspaces);
                // Save the user's text only once per burst of edits.
                if !self.restore_pending {
                    self.saved = cb.get_text().ok();
                }
                if cb.set_text(edit.text.clone()).is_ok() {
                    self.keys.paste_chord();
                    self.restore_pending = true;
                } else {
                    // Clipboard busy: fall back to direct typing.
                    self.keys.unicode(0, &edit.text);
                }
            }
            _ => self.keys.unicode(edit.backspaces, &edit.text),
        }
    }

    /// Clipboard mode was asked for, but the clipboard could not be opened, so
    /// every edit is typed directly (Unicode mode) instead. 0.5.2 (M2): the
    /// platform layer uses this to tell the user instead of falling back silently.
    #[cfg_attr(not(windows), allow(dead_code))]
    pub fn clipboard_unavailable(&self) -> bool {
        self.mode == Mode::Clipboard && self.clipboard.is_none()
    }

    /// True if the caller still has to call [`Self::restore_clipboard`].
    #[cfg_attr(not(windows), allow(dead_code))]
    pub fn restore_pending(&self) -> bool {
        self.restore_pending
    }

    /// Put the user's saved clipboard text back. Safe to call at any time; does
    /// nothing when no restore is pending.
    #[cfg_attr(not(windows), allow(dead_code))]
    pub fn restore_clipboard(&mut self) {
        if !self.restore_pending {
            return;
        }
        self.restore_pending = false;
        let saved = self.saved.take();
        if let (Some(cb), Some(prev)) = (self.clipboard.as_mut(), saved) {
            let _ = cb.set_text(prev);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Default)]
    struct FakeKeys {
        log: Vec<String>,
    }

    impl Keys for FakeKeys {
        fn backspace(&mut self, n: usize) {
            self.log.push(format!("bs{n}"));
        }
        fn paste_chord(&mut self) {
            self.log.push("paste".into());
        }
        fn unicode(&mut self, backspaces: usize, text: &str) {
            self.log.push(format!("uni{backspaces}:{text}"));
        }
    }

    fn edit(backspaces: usize, text: &str) -> Edit {
        Edit {
            backspaces,
            text: text.into(),
        }
    }

    #[test]
    fn mode_parse() {
        assert_eq!(Mode::parse("Unicode"), Some(Mode::Unicode));
        assert_eq!(Mode::parse("PASTE"), Some(Mode::Clipboard));
        assert_eq!(Mode::parse("x"), None);
    }

    #[test]
    fn unicode_mode_sends_one_batch_and_never_needs_a_restore() {
        let mut inj = Injector::with_deferred_restore(FakeKeys::default(), Mode::Unicode);
        inj.apply(&edit(1, "ಕೀ"));
        inj.apply(&Edit::default()); // no-op sends nothing
        assert_eq!(inj.keys.log, vec!["uni1:ಕೀ".to_string()]);
        assert!(!inj.restore_pending());
        inj.restore_clipboard(); // harmless
        assert!(!inj.restore_pending());
    }

    #[test]
    fn unicode_mode_never_touches_the_clipboard() {
        let mut inj = Injector::with_deferred_restore(FakeKeys::default(), Mode::Unicode);
        assert!(inj.clipboard.is_none(), "no clipboard object in Unicode mode");
        for i in 0..5 {
            inj.apply(&edit(i, "ಕ"));
        }
        assert!(inj.keys.log.iter().all(|l| l.starts_with("uni")));
        assert!(!inj.restore_pending());
    }

    #[test]
    fn missing_clipboard_is_reported_only_in_clipboard_mode() {
        let mut inj = Injector::with_deferred_restore(FakeKeys::default(), Mode::Clipboard);
        inj.clipboard = None; // as if the clipboard could not be opened
        assert!(inj.clipboard_unavailable());
        let uni = Injector::with_deferred_restore(FakeKeys::default(), Mode::Unicode);
        assert!(!uni.clipboard_unavailable());
    }

    #[test]
    fn backspace_only_edit_in_clipboard_mode_types_directly() {
        // No clipboard object needed: an empty text never goes via the clipboard.
        let mut inj = Injector::with_deferred_restore(FakeKeys::default(), Mode::Clipboard);
        inj.clipboard = None;
        inj.apply(&edit(2, ""));
        assert_eq!(inj.keys.log, vec!["uni2:".to_string()]);
        assert!(!inj.restore_pending());
    }
}
