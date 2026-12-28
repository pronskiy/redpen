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
pub mod learn;
#[cfg(target_os = "macos")]
pub mod run;
#[cfg(target_os = "macos")]
pub mod spell;

use crate::config::{self, Config};
use detect::Lists;
use engine::Mode;
use keys::Gesture;
use learn::Lesson;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

/// What config.json says about the switcher, parsed. A value that doesn't parse is logged
/// and replaced by its default, so a typo never turns the switcher off unnoticed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Settings {
    pub gesture: Gesture,
    pub lists: Lists,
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
            lists: Lists { never: words(&c.switcher_exceptions), always: words(&c.switcher_always) },
            apps,
            switch_ms: c.switcher_delays.switch_ms.min(200),
            retype_ms: c.switcher_delays.retype_ms.min(200),
        }
    }
}

fn words(list: &[String]) -> HashSet<String> {
    list.iter().map(|w| w.trim().to_lowercase()).filter(|w| !w.is_empty()).collect()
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

/// The app's own state, which nobody edits by hand: the switcher's on/off, and real words
/// converted by hand once.
fn state_path(dir: &Path) -> PathBuf {
    dir.join("state.json")
}

/// Off unless turned on from the tray: an active keyboard tap is not something a public app
/// switches on unasked.
pub fn load_enabled(dir: &Path) -> bool {
    load_state(dir)["switcher"].as_bool().unwrap_or(false)
}

pub fn save_enabled(dir: &Path, on: bool) {
    save_state(dir, "switcher", on.into());
}

fn load_state(dir: &Path) -> serde_json::Value {
    std::fs::read_to_string(state_path(dir))
        .ok()
        .and_then(|s| serde_json::from_str::<serde_json::Value>(&s).ok())
        .filter(|v| v.is_object())
        .unwrap_or_else(|| serde_json::json!({}))
}

/// The tray writes from the main thread and lessons from the chores thread.
static STATE: Mutex<()> = Mutex::new(());

fn save_state(dir: &Path, key: &str, value: serde_json::Value) {
    let _one = STATE.lock().unwrap_or_else(|e| e.into_inner());
    let mut v = load_state(dir);
    v[key] = value;
    let path = state_path(dir);
    if let Err(e) = std::fs::write(&path, serde_json::to_string_pretty(&v).unwrap_or_default()) {
        eprintln!("[redpen] could not save {}: {e}", path.display());
    }
}

/// So many words wait for a second convert; the oldest go first.
const ONCE_KEEP: usize = 200;

/// Hold a lesson about a real word until it is given twice, across restarts.
fn settle(dir: &Path, lesson: Lesson) -> Lesson {
    let mut once: Vec<String> = serde_json::from_value(load_state(dir)["converted_once"].clone()).unwrap_or_default();
    let had = once.iter().any(|w| w == lesson.typed());
    let waits = matches!(lesson, Lesson::Always { sure: false, .. }) && !had;
    if had || waits {
        once.retain(|w| w != lesson.typed());
        if waits {
            once.push(lesson.typed().to_string());
        }
        let skip = once.len().saturating_sub(ONCE_KEEP);
        save_state(dir, "converted_once", once[skip..].into());
    }
    match lesson {
        Lesson::Always { typed, other, sure } => Lesson::Always { typed, other, sure: sure || had },
        l => l,
    }
}

/// Write lessons into `switcher_exceptions` and `switcher_always` of config.json, touching
/// nothing else there. An error leaves the file as it was.
fn save_lessons(config: &Path, lessons: &[Lesson]) -> Result<bool, String> {
    config::edit(config, |c| {
        let read = |k: &str| -> Vec<String> { c.get(k).and_then(|v| serde_json::from_value(v.clone()).ok()).unwrap_or_default() };
        let (mut never, mut always) = (read("switcher_exceptions"), read("switcher_always"));
        let changed = lessons.iter().fold(false, |any, l| l.apply(&mut never, &mut always) | any);
        if changed {
            for (key, list) in [("switcher_exceptions", never), ("switcher_always", always)] {
                if !list.is_empty() || c.contains_key(key) {
                    c.insert(key.into(), list.into());
                }
            }
        }
        changed
    })
}

/// Lessons over what the settings say, for the switcher to use right away.
fn taught(lists: &Lists, lessons: &[Lesson]) -> Lists {
    let sorted = |s: &HashSet<String>| s.iter().cloned().collect::<Vec<_>>();
    let (mut never, mut always) = (sorted(&lists.never), sorted(&lists.always));
    for l in lessons {
        l.apply(&mut never, &mut always);
    }
    Lists { never: never.into_iter().collect(), always: always.into_iter().collect() }
}

/// Up to 0.1.8 undone words went to this file; `run.rs` moves them to config.json once.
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
        assert!(s.lists.never.contains("git"));
        assert_eq!(s.lists.never.len(), 1);
    }

    fn tmp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("redpen-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }
    fn always(typed: &str, sure: bool) -> Lesson {
        Lesson::Always { typed: typed.into(), other: "other".into(), sure }
    }

    #[test]
    fn a_real_word_is_learned_the_second_time() {
        let d = tmp("settle");
        save_enabled(&d, true);
        assert_eq!(settle(&d, always("зк", true)), always("зк", true), "no word: at once");
        assert_eq!(settle(&d, always("рун", false)), always("рун", false));
        assert_eq!(settle(&d, always("рун", false)), always("рун", true));
        assert_eq!(settle(&d, always("рун", false)), always("рун", false), "counted from the start again");
        settle(&d, Lesson::Forget { typed: "рун".into() });
        assert_eq!(settle(&d, always("рун", false)), always("рун", false), "converted back in between");
        assert!(load_enabled(&d), "the rest of the state is kept");
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn lessons_land_in_config_and_nothing_else_moves() {
        let d = tmp("lessons");
        let p = d.join("config.json");
        std::fs::write(&p, r#"{"model": "m", "api_key": "k", "switcher_exceptions": ["Git"], "mine": 1}"#).unwrap();
        assert_eq!(save_lessons(&p, &[always("зк", true), Lesson::Never { typed: "ey".into(), other: "ун".into() }]), Ok(true));
        let text = std::fs::read_to_string(&p).unwrap();
        let v: serde_json::Value = serde_json::from_str(&text).unwrap();
        assert_eq!(v["switcher_exceptions"], serde_json::json!(["Git", "ey"]));
        assert_eq!(v["switcher_always"], serde_json::json!(["зк"]));
        assert_eq!((&v["api_key"], &v["mine"]), (&"k".into(), &1.into()), "even a key redpen doesn't know");
        assert!(text.find("model") < text.find("api_key"), "in the order they were");
        assert_eq!(save_lessons(&p, &[always("зк", true)]), Ok(false), "nothing new, nothing written");
        let s = Settings::from_config(&Config::load_from(&p));
        assert!(s.lists.always.contains("зк") && s.lists.never.contains("ey"));
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn unsaved_lessons_count_until_a_restart() {
        let l = Lists { never: ["зк".to_string()].into(), ..Default::default() };
        let t = taught(&l, &[always("зк", true)]);
        assert!(t.never.is_empty() && t.always.contains("зк"));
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
