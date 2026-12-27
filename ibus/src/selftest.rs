//! selftest.rs — `kannada-vedic-ibus --selftest`: runs the whole typing pipeline
//! (keys → handler → engine → commit / preedit) without IBus. If this passes
//! but typing in an application does not, the problem is in the connection to
//! IBus, not in the typing rules.

use std::sync::atomic::AtomicBool;
use std::sync::Arc;

use crate::handler::{FakeApp, Handler, Out, CONTROL_MASK, SHIFT_MASK};
use crate::wire;

/// (keys typed, what should appear)
const CASES: &[(&str, &str)] = &[
    ("namaste ", "ನಮಸ್ತೆ "),
    ("kannaDa ", "ಕನ್ನಡ "),
    ("saMskRRita ", "ಸಂಸ್ಕೃತ "),
    ("kShetra ", "ಕ್ಷೆತ್ರ "),
    ("jQa ", "\u{0C9C}\u{0CBC} "),
    ("agni'mILE' ", "ಅಗ್ನಿ\u{0951}ಮೀಳೇ\u{0951} "),
    ("ka_ ", "ಕ\u{0952} "),
    ("g`M ", "\u{A8F3} "), // the single agama sign (Vedic mode)
    ("2026", "೨೦೨೬"),
    ("ka 2026", "ಕ ೨೦೨೬"),
];

fn new_handler() -> Handler {
    Handler::new(true, true, Arc::new(AtomicBool::new(true)))
}

pub fn run() -> i32 {
    println!("kannada-vedic-ibus {} self-test", crate::VERSION);
    let mut failed = 0;
    let mut total = 0;
    let mut check = |name: &str, got: String, want: &str| {
        total += 1;
        if got == want {
            println!("  ok    {name}");
        } else {
            failed += 1;
            println!("  FAIL  {name}\n          got  {got:?}\n          want {want:?}");
        }
    };

    for (keys, want) in CASES {
        let mut h = new_handler();
        let mut app = FakeApp::default();
        app.type_str(&mut h, keys);
        check(&format!("type {keys:?}"), app.visible(), want);
    }

    // The word is underlined while it is typed and committed when it ends.
    {
        let mut h = new_handler();
        let mut app = FakeApp::default();
        app.type_str(&mut h, "namaste");
        check("preedit while typing", app.preedit.clone(), "ನಮಸ್ತೆ");
        check("nothing committed yet", app.text.clone(), "");
    }

    // A very long word is not broken in two.
    {
        let word = "ka".repeat(40) + "a";
        let mut h = new_handler();
        let mut app = FakeApp::default();
        app.type_str(&mut h, &word);
        check(
            "long word (81 keys) continues",
            app.visible(),
            &(String::from("ಕ").repeat(39) + "ಕಾ"),
        );
    }

    // Ctrl+C commits the word and passes through; Ctrl+Shift+K switches typing off.
    {
        let mut h = new_handler();
        let mut app = FakeApp::default();
        app.type_str(&mut h, "ka");
        app.press(&mut h, 'c' as u32, CONTROL_MASK);
        check("Ctrl+C commits the word", app.visible(), "ಕ");
        app.press(&mut h, 'K' as u32, CONTROL_MASK | SHIFT_MASK);
        app.type_str(&mut h, "ka");
        check("typing off: keys pass", app.visible(), "ಕka");
    }

    // The panel menu (stage B): the toggles report their state, and the wire
    // format has the shape IBus expects.
    {
        let mut h = new_handler();
        h.key('K' as u32, CONTROL_MASK | SHIFT_MASK);
        check(
            "hotkey reports typing off to the panel",
            format!("{:?}", h.take_out()),
            "[Typing(false)]",
        );
        h.set_typing(true);
        check(
            "panel switch reports typing on",
            format!("{:?}", h.take_out()),
            "[Typing(true)]",
        );
        let mut h = new_handler();
        let mut app = FakeApp::default();
        app.type_str(&mut h, "ka");
        h.set_vedic(false);
        let outs = h.take_out();
        check(
            "Vedic switch commits the word",
            format!("{}", outs.iter().filter(|o| matches!(o, Out::Commit(_))).count()),
            "1",
        );
        let item = wire::Prop {
            key: "vedic",
            label: "Vedic mode",
            tooltip: "tip",
            symbol: "",
            checked: true,
        };
        check(
            "panel item format",
            wire::property(&item).value_signature().to_string(),
            "(sa{sv}suvsvbbuvv)",
        );
        check(
            "panel list format",
            wire::prop_list(&[item]).value_signature().to_string(),
            "(sa{sv}av)",
        );
    }

    // The log helper must not panic (it is used on every start).
    crate::logfile::line("self-test ran");

    if failed == 0 {
        println!("\nAll {total} checks passed.");
        0
    } else {
        println!("\n{failed} of {total} checks FAILED.");
        1
    }
}
