//! Epic G: the keyboard-layout switcher.
//!
//! `layout` turns the keys of a word into text in either layout, `detect` decides whether
//! the word was typed in the wrong one, and `spell` answers that with macOS's own spell
//! checker (G1). `keys` keeps what was typed since the last boundary and spots the convert
//! key, `engine` plans a fix or a convert, `focus` says whether the caret is in a text field,
//! and `run` is the tap that puts them in the keystroke path (G2).

pub mod detect;
pub mod engine;
#[cfg(target_os = "macos")]
pub mod focus;
pub mod keys;
pub mod layout;
#[cfg(target_os = "macos")]
pub mod run;
#[cfg(target_os = "macos")]
pub mod spell;

use crate::config::Config;
use engine::Mode;
use keys::Gesture;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

/// What config.json says about the switcher, parsed. A value that doesn't parse is logged
/// and replaced by its default, so a typo never turns the switcher off unnoticed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Settings {
    pub gesture: Gesture,
    /// Lowercase.
    pub exceptions: HashSet<String>,
    pub apps: HashMap<String, Mode>,
    pub switch_ms: u64,
    pub retype_ms: u64,
}

impl Settings {
    pub fn from_config(c: &Config) -> Self {
        let gesture = Gesture::parse(&c.switcher_key).unwrap_or_else(|| {
            eprintln!(
                "[redpen] switcher_key {:?} is not one of double_shift, option, right_option, double_option, right_command; using double_shift",
                c.switcher_key
            );
            Gesture::DoubleShift
        });
        let apps = c
            .switcher_apps
            .iter()
            .filter_map(|(id, m)| match Mode::parse(m) {
                Some(mode) => Some((id.clone(), mode)),
                None => {
                    eprintln!("[redpen] switcher_apps: {id} has {m:?}, not auto, manual, off or trust; ignored");
                    None
                }
            })
            .collect();
        Self {
            gesture,
            exceptions: c.switcher_exceptions.iter().map(|w| w.trim().to_lowercase()).filter(|w| !w.is_empty()).collect(),
            apps,
            switch_ms: c.switcher_delays.switch_ms.min(200),
            retype_ms: c.switcher_delays.retype_ms.min(200),
        }
    }
}

/// Where the switcher keeps its files: next to config.json.
pub fn dir() -> PathBuf {
    Config::path().parent().map(Path::to_path_buf).unwrap_or_default()
}

pub fn exceptions_path(dir: &Path) -> PathBuf {
    dir.join("switcher-exceptions.txt")
}

pub fn journal_path(dir: &Path) -> PathBuf {
    dir.join("switcher.log")
}

/// The switcher's own notes: focus answers, layout disagreements, fixes it held back. The
/// installed app has no terminal, so this is where they can be read.
pub fn debug_log_path(dir: &Path) -> PathBuf {
    dir.join("switcher-debug.log")
}

/// The app's own state, which nobody edits by hand (decision #62 keeps code out of
/// config.json). Only the switcher's on/off lives here so far.
fn state_path(dir: &Path) -> PathBuf {
    dir.join("state.json")
}

/// Off unless turned on from the tray: an active keyboard tap is not something a public app
/// switches on unasked.
pub fn load_enabled(dir: &Path) -> bool {
    std::fs::read_to_string(state_path(dir))
        .ok()
        .and_then(|s| serde_json::from_str::<serde_json::Value>(&s).ok())
        .and_then(|v| v.get("switcher").and_then(|b| b.as_bool()))
        .unwrap_or(false)
}

pub fn save_enabled(dir: &Path, on: bool) {
    let path = state_path(dir);
    let mut v = std::fs::read_to_string(&path)
        .ok()
        .and_then(|s| serde_json::from_str::<serde_json::Value>(&s).ok())
        .filter(|v| v.is_object())
        .unwrap_or_else(|| serde_json::json!({}));
    v["switcher"] = serde_json::Value::Bool(on);
    if let Err(e) = std::fs::write(&path, serde_json::to_string_pretty(&v).unwrap_or_default()) {
        eprintln!("[redpen] could not save {}: {e}", path.display());
    }
}

/// One word per line; `#` starts a comment.
pub fn parse_exceptions(text: &str) -> HashSet<String> {
    text.lines()
        .map(|l| l.split('#').next().unwrap_or("").trim().to_lowercase())
        .filter(|w| !w.is_empty())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bad_values_fall_back_instead_of_breaking() {
        let mut c = Config { switcher_key: "tripple_shift".into(), ..Default::default() };
        c.switcher_apps.insert("com.example".into(), "sometimes".into());
        c.switcher_apps.insert("com.mitchellh.ghostty".into(), "off".into());
        c.switcher_exceptions = vec![" Git ".into(), "".into()];
        let s = Settings::from_config(&c);
        assert_eq!(s.gesture, Gesture::DoubleShift);
        assert_eq!(s.apps.len(), 1);
        assert!(s.exceptions.contains("git"));
        assert_eq!(s.exceptions.len(), 1);
    }

    #[test]
    fn on_off_survives_a_restart_and_keeps_other_state() {
        let d = std::env::temp_dir().join(format!("redpen-state-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        assert!(!load_enabled(&d), "off by default");
        std::fs::write(state_path(&d), r#"{"other": 1}"#).unwrap();
        save_enabled(&d, true);
        assert!(load_enabled(&d));
        let v: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(state_path(&d)).unwrap()).unwrap();
        assert_eq!(v["other"], 1);
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn exceptions_file_is_one_word_a_line() {
        let e = parse_exceptions("Ghbdtn\n# a comment\n  git  # tool\n\n");
        assert_eq!(e, ["ghbdtn", "git"].into_iter().map(String::from).collect());
    }
}
