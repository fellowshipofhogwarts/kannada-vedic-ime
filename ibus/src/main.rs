//! kannada-vedic-ibus — the Linux input method: an IBus engine written in Rust.
//!
//! IBus starts this program itself (see the component file in the .deb, or the
//! one written by `tools/dev_register.sh`) with `--ibus`. It connects to
//! ibus-daemon over D-Bus, offers the engine "kannada-vedic", and then answers
//! key events: the word being typed is shown underlined (preedit) and committed
//! when it ends. A small menu in the IBus panel switches typing, Vedic mode and
//! Kannada digits.
//!
//! Module map
//!   engine.rs / mapping.rs / settings.rs   shared with the Windows app (../../src)
//!   handler.rs   key event → engine → "commit this" / "show this preedit" (pure, tested)
//!   wire.rs      the IBus formats on D-Bus (IBusText, IBusProperty, IBusPropList)
//!   store.rs     saves the two panel switches into settings.txt
//!   bus.rs       finds the address of the running ibus-daemon
//!   service.rs   the D-Bus objects: factory + engine
//!   selftest.rs  `--selftest`: checks the typing pipeline without IBus
//!   logfile.rs   ~/.cache/kannada-ime/ibus.log (events only, never typed text)
#![allow(dead_code)] // the shared files contain things only the Windows app uses

// The shared typing engine: the same files as the Windows app, not copies.
#[path = "../../src/engine.rs"]
mod engine;
#[path = "../../src/mapping.rs"]
mod mapping;
#[path = "../../src/settings.rs"]
mod settings;

mod bus;
mod handler;
mod logfile;
mod selftest;
mod service;
mod store;
mod wire;

pub const VERSION: &str = env!("CARGO_PKG_VERSION");

const HELP: &str = "\
kannada-vedic-ibus — Kannada Vedic input method for IBus

USAGE: kannada-vedic-ibus [OPTION]
  --ibus          run as the IBus engine (what ibus-daemon does)
  --selftest      check the typing engine without IBus and exit
  -V, --version   print the version
  -h, --help      this help

Log file: ~/.cache/kannada-ime/ibus.log (events only, never what you type).";

fn main() {
    // A crash must leave a trace for the bug report, but never the panic message:
    // it can quote the text that was being typed. Only the place is logged.
    std::panic::set_hook(Box::new(|info| {
        let place = info
            .location()
            .map(|l| format!("{}:{}", l.file(), l.line()))
            .unwrap_or_else(|| "unknown place".to_string());
        logfile::line(&format!("PANIC at {place} (message withheld: it may contain typed text)"));
    }));

    let args: Vec<String> = std::env::args().skip(1).collect();
    let code = match args.first().map(String::as_str) {
        Some("-V") | Some("--version") => {
            println!("kannada-vedic-ibus {VERSION}");
            0
        }
        Some("-h") | Some("--help") => {
            println!("{HELP}");
            0
        }
        Some("--selftest") => selftest::run(),
        None | Some("--ibus") | Some("--standalone") => match service::run() {
            Ok(()) => 0,
            Err(e) => {
                logfile::line(&format!("engine stopped: {e}"));
                eprintln!("kannada-vedic-ibus: {e}");
                1
            }
        },
        Some(other) => {
            eprintln!("kannada-vedic-ibus: unknown option {other:?}\n\n{HELP}");
            2
        }
    };
    std::process::exit(code);
}
