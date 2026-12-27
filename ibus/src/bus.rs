//! bus.rs — finds the D-Bus address of the running ibus-daemon.
//!
//! IBus does not use the normal session bus: it runs its own private bus, and
//! its address changes with every session. Three ways to find it, in order:
//!
//! 1. `$IBUS_ADDRESS` (ibus-daemon sets it for engines it starts),
//! 2. the output of `ibus address`,
//! 3. the newest file in `~/.config/ibus/bus/` (what `ibus address` reads).

use std::path::PathBuf;
use std::time::SystemTime;

pub fn address() -> Result<String, String> {
    if let Some(a) = std::env::var_os("IBUS_ADDRESS") {
        let a = a.to_string_lossy().trim().to_string();
        if !a.is_empty() {
            return Ok(a);
        }
    }
    if let Ok(out) = std::process::Command::new("ibus").arg("address").output() {
        if out.status.success() {
            let a = String::from_utf8_lossy(&out.stdout).trim().to_string();
            if a.starts_with("unix:") || a.starts_with("tcp:") {
                return Ok(a);
            }
        }
    }
    from_address_file()
}

/// The `IBUS_ADDRESS=` line of the newest file in `<config>/ibus/bus/`.
fn from_address_file() -> Result<String, String> {
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))
        .ok_or_else(|| "cannot find the IBus address: HOME is not set".to_string())?;
    let dir = base.join("ibus").join("bus");
    let entries = std::fs::read_dir(&dir).map_err(|e| {
        format!(
            "cannot find the IBus address ({}: {e}). Is IBus running? Try: ibus-daemon -drx",
            dir.display()
        )
    })?;
    let mut best: Option<(SystemTime, String)> = None;
    for entry in entries.flatten() {
        let Ok(text) = std::fs::read_to_string(entry.path()) else {
            continue;
        };
        let Some(addr) = text.lines().find_map(|l| l.strip_prefix("IBUS_ADDRESS=")) else {
            continue;
        };
        let modified = entry
            .metadata()
            .and_then(|m| m.modified())
            .unwrap_or(SystemTime::UNIX_EPOCH);
        if best.as_ref().map_or(true, |(t, _)| modified > *t) {
            best = Some((modified, addr.trim().to_string()));
        }
    }
    best.map(|(_, a)| a)
        .ok_or_else(|| format!("no IBus address found in {}", dir.display()))
}
