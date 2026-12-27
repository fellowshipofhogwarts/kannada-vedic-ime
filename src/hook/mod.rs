//! hook — global keyboard interception (Windows).
//!
//! The Windows backend (win.rs):
//!
//! * runs on its own thread (the UI thread must stay free for the tray),
//! * while the engine is OFF, changes nothing except watching for the hotkey,
//! * while ON, swallows phonetic keys and injects the engine's edits,
//! * ignores events it injected itself,
//! * flushes the engine on mouse clicks, focus changes and ON/OFF flips,
//! * on Ctrl+Shift+K flips [`AppState`] and calls `on_hotkey` so the UI thread can
//!   update the tray icon and show a toast.
//!
//! Linux does not use a hook: its input method is the IBus engine in `ibus/`, a
//! separate program that shares engine.rs, mapping.rs and settings.rs with this
//! one. This crate is the Windows app: build and test it on Windows. On Linux the
//! tray libraries (tao, tray-icon) need the GTK development packages, which a
//! plain Linux Mint does not have, so `cargo test` in the project's main folder
//! fails there; use `cargo test` inside `ibus/` instead.
//!
//! The non-Windows stub at the bottom keeps the code free of Windows-only items
//! outside win.rs, so the crate can be type-checked where the GTK packages exist.
//! It only says where the Linux input method is.
use crate::inject::Mode;
use crate::state::AppState;
use std::sync::Arc;

#[cfg_attr(not(windows), allow(dead_code))]
pub struct HookConfig {
    pub state: Arc<AppState>,
    pub mode: Mode,
    /// Called on the hook thread right after the hotkey flipped the state.
    /// Must be quick and non-blocking (it just posts an event to the UI loop).
    pub on_hotkey: Arc<dyn Fn() + Send + Sync>,
    /// Called (from the hook thread) if the keyboard hook cannot start, with a
    /// short human-readable reason. Typing then silently does nothing, so the UI
    /// uses this to show a warning toast.
    pub on_error: Arc<dyn Fn(String) + Send + Sync>,
}

// Pure and OS-independent so it can be unit-tested everywhere; only the Windows
// hook uses it.
#[cfg_attr(not(windows), allow(dead_code))]
mod filter;

#[cfg(windows)]
mod win;
#[cfg(windows)]
pub use win::{single_instance, spawn};

/// Not Windows: there is no hook. Say where the Linux input method is.
#[cfg(not(windows))]
pub fn spawn(cfg: HookConfig) {
    (cfg.on_error)(
        "This program is the Windows app. On Linux, install the IBus input method \
         (package kannada-vedic-ibus)."
            .into(),
    );
}

#[cfg(not(windows))]
pub fn single_instance() -> bool {
    true
}
