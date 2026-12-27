#!/usr/bin/env python3
"""Adds event logging (names only, never typed text) to the IBus engine, to find out
why a word in progress is lost when a panel menu item is clicked (stage B, test 9).

Run once from the `ibus` folder:   python3 add_event_log.py
It checks every spot first and changes nothing if one does not match.
"""
import pathlib, sys

ROOT = pathlib.Path.cwd()
HANDLER = ROOT / "src" / "handler.rs"
SERVICE = ROOT / "src" / "service.rs"

EDITS = {
    HANDLER: [
        ('''    pub fn typing_on(&self) -> bool {
        self.typing.load(Ordering::Relaxed)
    }
''', '''    pub fn typing_on(&self) -> bool {
        self.typing.load(Ordering::Relaxed)
    }

    /// Whether a word is being typed (for the log: never the text itself).
    pub fn has_word(&self) -> bool {
        !self.engine.preedit().is_empty()
    }
'''),
    ],
    SERVICE: [
        ('''    /// Send what the handler produced, in order. A failure is logged, never fatal.
    async fn send(&mut self) {''', '''    /// Log an event: its name and whether a word was in progress (never the text).
    fn note(&self, event: &str) {
        logfile::line(&format!(
            "engine {}: {event} (word in progress: {})",
            self.id,
            if self.h.has_word() { "yes" } else { "no" }
        ));
    }

    /// Send what the handler produced, in order. A failure is logged, never fatal.
    async fn send(&mut self) {'''),
        ('''    async fn focus_in(&mut self) {
        // The settings file''', '''    async fn focus_in(&mut self) {
        self.note("focus_in");
        // The settings file'''),
        ('''    async fn focus_out(&mut self) {
        self.h.flush();''', '''    async fn focus_out(&mut self) {
        self.note("focus_out");
        self.h.flush();'''),
        ('''    async fn reset(&mut self) {
        self.h.discard();''', '''    async fn reset(&mut self) {
        self.note("reset");
        self.h.discard();'''),
        ('''    async fn enable(&mut self) {
        self.h.discard();''', '''    async fn enable(&mut self) {
        self.note("enable");
        self.h.discard();'''),
        ('''    async fn disable(&mut self) {
        self.h.flush();''', '''    async fn disable(&mut self) {
        self.note("disable");
        self.h.flush();'''),
        ('''        let on = state == STATE_CHECKED;
        match name.as_str() {''', '''        let on = state == STATE_CHECKED;
        self.note(&format!("property_activate {name} -> {}", if on { "on" } else { "off" }));
        match name.as_str() {'''),
    ],
}


def main():
    plan, problems = [], []
    for path, edits in EDITS.items():
        if not path.exists():
            problems.append(f"{path}: file not found (run this from the ibus folder)")
            continue
        text = path.read_text(encoding="utf-8")
        for old, new in edits:
            if new in text:
                continue  # already applied
            if text.count(old) != 1:
                problems.append(f"{path.name}: expected this text once, found {text.count(old)}:\n    {old.splitlines()[0]!r}")
                continue
            text = text.replace(old, new)
        plan.append((path, text))
    if problems:
        print("Nothing was changed. Paste this to Copilot:\n")
        print("\n".join("  - " + p for p in problems))
        sys.exit(1)
    for path, text in plan:
        path.write_text(text, encoding="utf-8")
        print(f"  {path.name}: updated")
    print("\nDone. Next: cargo build --release, then bash ./tools/dev_register.sh")


if __name__ == "__main__":
    main()
