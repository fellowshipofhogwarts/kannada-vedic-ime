//! service.rs — the D-Bus side: what ibus-daemon talks to.
//!
//! ibus-daemon starts this program (`--ibus`). We connect to its private bus,
//! export a *factory* at /org/freedesktop/IBus/Factory, and then claim the bus
//! name of the component. When the user switches to "Kannada Vedic", the daemon
//! calls `CreateEngine("kannada-vedic")`; we export a new *engine* object and
//! return its path. From then on the daemon calls `ProcessKeyEvent`, `FocusIn`
//! and friends on that object, and we answer with signals: `CommitText`,
//! `UpdatePreeditText`, `HidePreeditText`.
//!
//! The panel menu works the same way: `RegisterProperties` shows three toggles
//! (typing, Vedic mode, Kannada digits), `PropertyActivate` is the user clicking
//! one, and `UpdateProperty` redraws it.
//!
//! Known limit (IBus, not this program): a word still being typed is lost when
//! its window loses focus, because IBus does not deliver text committed after
//! that. The README tells users to finish the word with Space first.
//!
//! All typing logic is in handler.rs; this file only moves bytes.

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;

use zbus::object_server::SignalEmitter;
use zbus::zvariant::{ObjectPath, OwnedObjectPath};
use zbus::{connection, fdo, interface, Connection};

use crate::handler::{Handler, Out};
use crate::settings::Settings;
use crate::{bus, logfile, store, wire};

/// Must match <name> in the component file.
pub const BUS_NAME: &str = "org.freedesktop.IBus.KannadaVedic";
/// Must match <engine><name> in the component file.
pub const ENGINE_NAME: &str = "kannada-vedic";
const FACTORY_PATH: &str = "/org/freedesktop/IBus/Factory";
const ENGINE_IFACE: &str = "org.freedesktop.IBus.Engine";

/// Names of the panel toggles (IBus sends them back in `PropertyActivate`).
const KEY_TYPING: &str = "typing";
const KEY_VEDIC: &str = "vedic";
const KEY_DIGITS: &str = "digits";
/// IBUS_PROP_STATE_CHECKED.
const STATE_CHECKED: u32 = 1;

/// Run until ibus-daemon goes away.
pub fn run() -> Result<(), String> {
    let address = bus::address()?;
    logfile::line(&format!(
        "kannada-vedic-ibus {} started (pid {})",
        crate::VERSION,
        std::process::id()
    ));
    zbus::block_on(serve(address)).map_err(|e| format!("D-Bus error: {e}"))
}

async fn serve(address: String) -> zbus::Result<()> {
    let conn = connection::Builder::address(address.as_str())?.build().await?;
    // The factory is exported BEFORE the name is claimed, so the daemon can
    // never call CreateEngine on something that is not there yet.
    let factory = Factory {
        conn: conn.clone(),
        typing: Arc::new(AtomicBool::new(true)),
        next: AtomicU64::new(1),
    };
    conn.object_server().at(FACTORY_PATH, factory).await?;
    conn.request_name(BUS_NAME).await?;
    logfile::line("registered on the IBus bus; waiting for engine requests");
    std::future::pending::<()>().await;
    Ok(())
}

// ---------------------------------------------------------------------------
// Factory
// ---------------------------------------------------------------------------

struct Factory {
    conn: Connection,
    /// Typing on/off (Ctrl+Shift+K), shared by every engine we create.
    typing: Arc<AtomicBool>,
    next: AtomicU64,
}

#[interface(name = "org.freedesktop.IBus.Factory")]
impl Factory {
    async fn create_engine(&self, engine_name: &str) -> fdo::Result<OwnedObjectPath> {
        if engine_name != ENGINE_NAME {
            return Err(fdo::Error::Failed(format!("unknown engine {engine_name:?}")));
        }
        let id = self.next.fetch_add(1, Ordering::Relaxed);
        let path = format!("/org/freedesktop/IBus/Engine/{id}");
        let fail = |what: &str, e: &dyn std::fmt::Display| {
            logfile::line(&format!("CreateEngine failed ({what}): {e}"));
            fdo::Error::Failed(format!("{what}: {e}"))
        };
        let object_path = ObjectPath::try_from(path.clone()).map_err(|e| fail("path", &e))?;
        let emitter = SignalEmitter::new(&self.conn, path.clone()).map_err(|e| fail("emitter", &e))?;
        // The same settings file as the Windows app (~/.config/kannada-ime/settings.txt).
        let settings = Settings::load_report().0;
        let engine = EngineObj {
            emitter,
            h: Handler::new(settings.vedic, settings.kannada_digits, self.typing.clone()),
            id,
        };
        self.conn
            .object_server()
            .at(path, engine)
            .await
            .map_err(|e| fail("export", &e))?;
        logfile::line(&format!("engine {id} created"));
        Ok(OwnedObjectPath::from(object_path))
    }
}

// ---------------------------------------------------------------------------
// Engine
// ---------------------------------------------------------------------------

struct EngineObj {
    emitter: SignalEmitter<'static>,
    h: Handler,
    id: u64,
}

impl EngineObj {
    /// The three panel toggles with their current state.
    fn props(&self) -> Vec<wire::Prop> {
        let on = self.h.typing_on();
        vec![
            wire::Prop {
                key: KEY_TYPING,
                label: "Kannada typing (Ctrl+Shift+K)",
                tooltip: "On: the letters you type become Kannada. Off: the keyboard types normally.",
                symbol: if on { "ಕ" } else { "A" },
                checked: on,
            },
            wire::Prop {
                key: KEY_VEDIC,
                label: "Vedic mode (accent keys, ꣳ)",
                tooltip: "On: the accent keys ' \" _ ^ and ꣳ work. Off: they type normally.",
                symbol: "",
                checked: self.h.vedic(),
            },
            wire::Prop {
                key: KEY_DIGITS,
                label: "Kannada digits (೧ ೨ ೩)",
                tooltip: "On: the number keys type Kannada digits. Off: 1 2 3 as usual.",
                symbol: "",
                checked: self.h.digits(),
            },
        ]
    }

    /// Show the three toggles in the IBus panel.
    async fn register_props(&self) {
        let list = wire::prop_list(&self.props());
        if let Err(e) = self
            .emitter
            .emit(ENGINE_IFACE, "RegisterProperties", &(list,))
            .await
        {
            logfile::line(&format!("engine {}: cannot register the panel menu: {e}", self.id));
        }
    }

    /// Redraw one panel toggle after its state changed.
    async fn update_prop(&self, key: &str) {
        let props = self.props();
        let Some(p) = props.iter().find(|p| p.key == key) else {
            return;
        };
        if let Err(e) = self
            .emitter
            .emit(ENGINE_IFACE, "UpdateProperty", &(wire::property(p),))
            .await
        {
            logfile::line(&format!("engine {}: cannot update the panel menu: {e}", self.id));
        }
    }

    /// Remember the two panel switches in settings.txt (shared with Windows).
    fn save_settings(&self) {
        if let Err(e) = store::save(self.h.vedic(), self.h.digits()) {
            logfile::line(&format!("engine {}: settings not saved: {e}", self.id));
        }
    }

    /// Send what the handler produced, in order. A failure is logged, never fatal.
    async fn send(&mut self) {
        for out in self.h.take_out() {
            let result = match out {
                Out::Commit(text) => {
                    self.emitter
                        .emit(ENGINE_IFACE, "CommitText", &(wire::ibus_text(&text, false),))
                        .await
                }
                Out::Preedit(text) if text.is_empty() => {
                    self.emitter.emit(ENGINE_IFACE, "HidePreeditText", &()).await
                }
                Out::Preedit(text) => {
                    let cursor = text.chars().count() as u32;
                    self.emitter
                        .emit(
                            ENGINE_IFACE,
                            "UpdatePreeditText",
                            // text, cursor position, visible, mode (0 = clear)
                            &(wire::ibus_text(&text, true), cursor, true, 0u32),
                        )
                        .await
                }
                Out::Typing(_) => {
                    // Ctrl+Shift+K or the panel: redraw the typing toggle.
                    self.update_prop(KEY_TYPING).await;
                    Ok(())
                }
            };
            if let Err(e) = result {
                logfile::line(&format!("engine {}: cannot send a signal: {e}", self.id));
            }
        }
    }
}

// Calls are handled one at a time, in the order they arrive (`spawn = false`):
// key events must never overtake each other.
#[interface(name = "org.freedesktop.IBus.Engine", spawn = false)]
impl EngineObj {
    async fn process_key_event(&mut self, keyval: u32, keycode: u32, state: u32) -> bool {
        let _ = keycode;
        let consumed = self.h.key(keyval, state);
        self.send().await;
        consumed
    }

    async fn focus_in(&mut self) {
        // The settings file may have been changed by the Windows-style switch
        // or by hand: pick it up whenever a text field gets focus.
        let (settings, problems) = Settings::load_report();
        for p in problems.iter().take(3) {
            logfile::line(p);
        }
        if settings.vedic != self.h.vedic() {
            self.h.set_vedic(settings.vedic);
        }
        if settings.kannada_digits != self.h.digits() {
            self.h.set_digits(settings.kannada_digits);
        }
        self.send().await;
        // IBus forgets the panel menu when focus moves: show it again, with the
        // current state (typing may have been switched in another window).
        self.register_props().await;
    }

    async fn focus_out(&mut self) {
        self.h.flush();
        self.send().await;
    }

    async fn reset(&mut self) {
        self.h.discard();
        self.send().await;
    }

    async fn enable(&mut self) {
        self.h.discard();
        self.send().await;
        self.register_props().await;
    }

    async fn disable(&mut self) {
        self.h.flush();
        self.send().await;
    }

    fn set_capabilities(&mut self, caps: u32) {
        let _ = caps;
    }

    fn set_cursor_location(&mut self, x: i32, y: i32, w: i32, h: i32) {
        let _ = (x, y, w, h);
    }

    /// The user clicked one of the panel toggles.
    async fn property_activate(&mut self, name: &str, state: u32) {
        let name = name.to_owned();
        let on = state == STATE_CHECKED;
        match name.as_str() {
            KEY_TYPING => self.h.set_typing(on),
            KEY_VEDIC => {
                self.h.set_vedic(on);
                self.save_settings();
            }
            KEY_DIGITS => {
                self.h.set_digits(on);
                self.save_settings();
            }
            other => {
                logfile::line(&format!("engine {}: unknown panel item {other:?}", self.id));
                return;
            }
        }
        // The word in progress was committed; for the typing toggle `send` also
        // redraws it (Out::Typing). The other two are redrawn here.
        self.send().await;
        if name.as_str() != KEY_TYPING {
            self.update_prop(&name).await;
        }
        logfile::line(&format!(
            "engine {}: panel item {name:?} set to {}",
            self.id,
            if on { "on" } else { "off" }
        ));
    }

    fn property_show(&mut self, name: &str) {
        let _ = name;
    }

    fn property_hide(&mut self, name: &str) {
        let _ = name;
    }

    fn page_up(&mut self) {}

    fn page_down(&mut self) {}

    fn cursor_up(&mut self) {}

    fn cursor_down(&mut self) {}

    fn candidate_clicked(&mut self, index: u32, button: u32, state: u32) {
        let _ = (index, button, state);
    }
}
