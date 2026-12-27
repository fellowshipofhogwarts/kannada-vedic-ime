//! store.rs — saves the two panel switches (Vedic mode, Kannada digits) into
//! the same settings.txt the Windows app uses, without touching anything else
//! in it: other keys (update_check), comments and lines this program does not
//! know all stay as they were. The write goes to a temporary file first and
//! then replaces the old file, so a crash can never leave half a file behind.

use std::path::{Path, PathBuf};

use crate::settings::{self, Settings};

/// The settings file (`~/.config/kannada-ime/settings.txt`).
pub fn file() -> Option<PathBuf> {
    settings::folder().map(|d| d.join("settings.txt"))
}

/// The new file text: `vedic=` and `kannada_digits=` set, every other line kept.
/// A duplicated key keeps only its first line; a missing key is appended.
pub fn update_text(old: &str, vedic: bool, digits: bool) -> String {
    let mut out = String::new();
    let (mut saw_vedic, mut saw_digits) = (false, false);
    for line in old.lines() {
        match line.split_once('=').map(|(k, _)| k.trim()) {
            Some("vedic") => {
                if !saw_vedic {
                    out.push_str(&format!("vedic={}\n", vedic as u8));
                    saw_vedic = true;
                }
            }
            Some("kannada_digits") => {
                if !saw_digits {
                    out.push_str(&format!("kannada_digits={}\n", digits as u8));
                    saw_digits = true;
                }
            }
            _ => {
                out.push_str(line);
                out.push('\n');
            }
        }
    }
    if !saw_vedic {
        out.push_str(&format!("vedic={}\n", vedic as u8));
    }
    if !saw_digits {
        out.push_str(&format!("kannada_digits={}\n", digits as u8));
    }
    out
}

/// Save into `path` (a missing file is created with all three choices).
pub fn save_to(path: &Path, vedic: bool, digits: bool) -> std::io::Result<()> {
    let old = std::fs::read_to_string(path).unwrap_or_default();
    let text = if old.trim().is_empty() {
        Settings {
            vedic,
            kannada_digits: digits,
            update_check: true,
        }
        .to_text()
    } else {
        update_text(&old, vedic, digits)
    };
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let tmp = path.with_extension("txt.tmp");
    std::fs::write(&tmp, text)?;
    std::fs::rename(&tmp, path).inspect_err(|_| {
        let _ = std::fs::remove_file(&tmp);
    })
}

/// Save into the real settings file.
pub fn save(vedic: bool, digits: bool) -> std::io::Result<()> {
    let path = file().ok_or_else(|| {
        std::io::Error::new(
            std::io::ErrorKind::NotFound,
            "no settings folder (HOME is not set)",
        )
    })?;
    save_to(&path, vedic, digits)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_file(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "kv_store_test_{}_{}",
            std::process::id(),
            name
        ));
        let _ = std::fs::remove_dir_all(&dir);
        dir.join("settings.txt")
    }

    #[test]
    fn known_lines_change_and_everything_else_stays() {
        let old = "# my notes\nvedic=1\nupdate_check=0\nfoo=bar\n";
        let new = update_text(old, false, true);
        assert!(new.contains("# my notes\n"));
        assert!(new.contains("vedic=0\n"));
        assert!(new.contains("update_check=0\n"));
        assert!(new.contains("foo=bar\n"));
        assert!(new.contains("kannada_digits=1\n"));
        assert!(!new.contains("vedic=1"));
    }

    #[test]
    fn duplicate_lines_collapse_to_one() {
        let new = update_text("vedic=1\nvedic=0\n", true, true);
        assert_eq!(new.matches("vedic=").count(), 1);
        assert!(new.starts_with("vedic=1\n"));
    }

    #[test]
    fn a_new_file_has_all_three_choices_and_reads_back() {
        let path = temp_file("new");
        save_to(&path, false, true).expect("saves");
        let text = std::fs::read_to_string(&path).expect("reads");
        let (s, problems) = Settings::parse_report(&text);
        assert!(problems.is_empty(), "{problems:?}");
        assert!(!s.vedic && s.kannada_digits && s.update_check);
        let _ = std::fs::remove_dir_all(path.parent().expect("has a folder"));
    }

    #[test]
    fn saving_keeps_the_windows_settings_and_leaves_no_temp_file() {
        let path = temp_file("keep");
        std::fs::create_dir_all(path.parent().expect("has a folder")).expect("folder");
        std::fs::write(&path, "update_check=0\n").expect("writes");
        save_to(&path, true, false).expect("saves");
        let text = std::fs::read_to_string(&path).expect("reads");
        let (s, _) = Settings::parse_report(&text);
        assert!(s.vedic && !s.kannada_digits && !s.update_check);
        assert!(!path.with_extension("txt.tmp").exists());
        let _ = std::fs::remove_dir_all(path.parent().expect("has a folder"));
    }
}
