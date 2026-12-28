//! The config the app and `evals/run.sh` share. One file, one shape — the harness has been
//! exercising this contract since before there was any Rust (decision #19).
//!
//! The system prompt is a *path*, not an inline string (decision #23): a 141-line prompt
//! escaped into JSON would be unreadable, which defeats the whole reason config is a file
//! you edit in an editor (decision #8). So hot reload watches **two** files — the JSON and
//! whatever `system_prompt_path` points at. An empty path uses the prompt compiled into the
//! app, so a fresh install works without a repo checkout (decision #53).

use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::{Arc, RwLock};

fn default_base_url() -> String { "https://api.anthropic.com".into() }
fn default_model() -> String { "claude-sonnet-5".into() }   // decision #25
fn default_effort() -> String { "medium".into() }
fn default_hotkey() -> String { "Alt+Cmd+E".into() }   // same string evals/run.sh writes
/// Runtime, not baked in: the matching `pubkey` has to live in `tauri.conf.json` because it
/// is paired with the signing key at build time, but the endpoint is only a URL, and keeping
/// it here means it hot-reloads with everything else. Empty switches update checks off.
fn default_update_endpoint() -> String {
    "https://github.com/pronskiy/redpen/releases/latest/download/latest.json".into()
}
// Integer points, not f64: `Config` derives `Eq` so that hot reload can compare two loads
// for equality, and f64 is not `Eq`. Half-point control is not worth losing that.
fn default_font_size() -> u8 { 15 }
/// How a correction is drawn in the line: `pen` writes it above the struck words, `inline`
/// puts it right after them, `tinted` does the same on a coloured wash. A string rather
/// than an enum so a typo degrades to the default in the card instead of failing the whole
/// parse and costing every other setting.
fn default_correction_style() -> String { "pen".into() }
/// Sonnet 5 at effort `low`, not Haiku: Haiku at `low` sent Dutch into Russian and calqued
/// idioms, and at `medium` still mistranslated "on second thought". Sonnet at `low` got every
/// sample right with the first token in 0.5–1.1 s (decision #44, reverses part of #42).
fn default_translate_model() -> String { "claude-sonnet-5".into() }
fn default_translate_effort() -> String { "low".into() }
fn default_switcher_key() -> String { "double_shift".into() }

/// Compiled in, so the critique works on a fresh install (decision #53).
/// `system_prompt_path` overrides it.
pub const BUNDLED_CRITIQUE_PROMPT: &str = include_str!("../../prompts/critique.md");

/// Compiled in, so translation works with zero setup (decision #43). `translate_prompt_path`
/// overrides it.
pub const BUNDLED_TRANSLATE_PROMPT: &str = include_str!("../../prompts/translate.md");

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Config {
    #[serde(default)]
    pub api_key: String,
    #[serde(default = "default_base_url")]
    pub base_url: String,
    #[serde(default = "default_model")]
    pub model: String,
    #[serde(default = "default_effort")]
    pub effort: String,
    #[serde(default = "default_hotkey")]
    pub hotkey: String,
    /// Base size for the card, in points. Everything else scales off it in `rem`.
    #[serde(default = "default_font_size")]
    pub font_size: u8,
    #[serde(default = "default_correction_style")]
    pub correction_style: String,
    #[serde(default)]
    pub system_prompt_path: String,
    #[serde(default = "default_update_endpoint")]
    pub update_endpoint: String,
    #[serde(default = "default_translate_model")]
    pub translate_model: String,
    #[serde(default = "default_translate_effort")]
    pub translate_effort: String,
    /// Empty means the bundled prompt.
    #[serde(default)]
    pub translate_prompt_path: String,
    /// The layout switcher's convert key (Epic G): `double_shift`, `option`, `right_option`,
    /// `double_option` or `right_command`.
    #[serde(default = "default_switcher_key")]
    pub switcher_key: String,
    /// Words the switcher never changes, in either layout. Undoing a fix adds one (`edit`).
    #[serde(default)]
    pub switcher_exceptions: Vec<String>,
    /// Words it always fixes, as they come out in the wrong layout ("зк" for "PR").
    /// Converting a word it left alone adds one.
    #[serde(default)]
    pub switcher_always: Vec<String>,
    /// Bundle id → `auto`, `manual`, `off` or `trust`, over the built-in defaults.
    #[serde(default)]
    pub switcher_apps: BTreeMap<String, String>,
    #[serde(default)]
    pub switcher_delays: SwitcherDelays,
}

/// Pauses in a fix, for an app that needs them. Every millisecond here is a millisecond of
/// typing held up, so both start at zero.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SwitcherDelays {
    /// After the layout switch, before the first Backspace.
    #[serde(default)]
    pub switch_ms: u64,
    /// After the Backspaces, before the word is typed again.
    #[serde(default)]
    pub retype_ms: u64,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            api_key: String::new(),
            base_url: default_base_url(),
            model: default_model(),
            effort: default_effort(),
            hotkey: default_hotkey(),
            font_size: default_font_size(),
            correction_style: default_correction_style(),
            system_prompt_path: String::new(),
            update_endpoint: default_update_endpoint(),
            translate_model: default_translate_model(),
            translate_effort: default_translate_effort(),
            translate_prompt_path: String::new(),
            switcher_key: default_switcher_key(),
            switcher_exceptions: Vec::new(),
            switcher_always: Vec::new(),
            switcher_apps: BTreeMap::new(),
            switcher_delays: SwitcherDelays::default(),
        }
    }
}

impl Config {
    /// `~/Library/Application Support/redpen/config.json` — deliberately not the
    /// identifier-derived Tauri path, so the app and the harness share one file.
    pub fn path() -> PathBuf {
        PathBuf::from(std::env::var("HOME").unwrap_or_default())
            .join("Library/Application Support/redpen")
            .join("config.json")
    }

    /// Never fails. A malformed file degrades to defaults rather than stopping the app —
    /// you will be editing this JSON by hand many times a day, and a stray comma should
    /// cost you a hotkey, not a running app.
    pub fn load_from(path: &Path) -> Self {
        match std::fs::read_to_string(path) {
            Ok(raw) => serde_json::from_str(&raw).unwrap_or_else(|e| {
                eprintln!("[redpen] {} is not valid JSON ({e}); using defaults", path.display());
                Self::default()
            }),
            Err(_) => Self::default(),
        }
    }

    /// Written so "Open Config" always has something to open.
    pub fn ensure_exists(path: &Path) -> std::io::Result<()> {
        if path.exists() {
            return Ok(());
        }
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        std::fs::write(path, serde_json::to_string_pretty(&Config::default()).unwrap_or_default())?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600));
        }
        Ok(())
    }
}

/// Change a few values of config.json from code, leaving the rest as it is: other values, their
/// order, keys redpen doesn't know, and the file's permissions. `change` says whether it changed
/// anything; if not, nothing is written.
///
/// The file holds the API key and is edited by hand, so this never guesses: a file that isn't a
/// valid config is an error, not a fresh start, and the new text replaces the old in one rename.
pub fn edit(path: &Path, change: impl FnOnce(&mut serde_json::Map<String, serde_json::Value>) -> bool) -> Result<bool, String> {
    let fail = |what: &str, e: &dyn std::fmt::Display| format!("{what} {}: {e}", path.display());
    // Through a symlink, so a config kept in a dotfiles folder stays a link.
    let real = std::fs::canonicalize(path).map_err(|e| fail("can't open", &e))?;
    let raw = std::fs::read_to_string(&real).map_err(|e| fail("can't read", &e))?;
    serde_json::from_str::<Config>(&raw).map_err(|e| fail("not a valid config,", &e))?;
    let mut v: serde_json::Value = serde_json::from_str(&raw).map_err(|e| fail("not valid JSON,", &e))?;
    let map = v.as_object_mut().ok_or_else(|| fail("not an object,", &"expected {…}"))?;
    if !change(map) {
        return Ok(false);
    }
    let text = serde_json::to_string_pretty(&v).map_err(|e| e.to_string())? + "\n";

    let tmp = real.with_file_name(format!(".config.json.{}.tmp", std::process::id()));
    let write = || -> std::io::Result<()> {
        use std::io::Write;
        let _ = std::fs::remove_file(&tmp);
        let mut options = std::fs::OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
        }
        let mut f = options.open(&tmp)?;
        f.write_all(text.as_bytes())?;
        f.sync_all()?;
        std::fs::set_permissions(&tmp, std::fs::metadata(&real)?.permissions())?;
        // Saved by an editor since it was read: theirs wins.
        if std::fs::read_to_string(&real)? != raw {
            return Err(std::io::Error::other("it changed meanwhile"));
        }
        std::fs::rename(&tmp, &real)
    };
    write().map(|()| true).map_err(|e| {
        let _ = std::fs::remove_file(&tmp);
        fail("can't write", &e)
    })
}

/// The config plus the prompt text it points at — resolved together so nothing downstream
/// has to know the prompt lives in a second file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Loaded {
    pub config: Config,
    pub system_prompt: String,
    /// Never empty: an unreadable override falls back to the bundled prompt.
    pub translate_prompt: String,
}

impl Loaded {
    pub fn load_from(config_path: &Path) -> Self {
        let config = Config::load_from(config_path);
        let system_prompt = if config.system_prompt_path.is_empty() {
            BUNDLED_CRITIQUE_PROMPT.to_string()
        } else {
            std::fs::read_to_string(&config.system_prompt_path).unwrap_or_else(|e| {
                eprintln!(
                    "[redpen] cannot read prompt {}: {e}; using the bundled one",
                    config.system_prompt_path
                );
                BUNDLED_CRITIQUE_PROMPT.to_string()
            })
        };
        let translate_prompt = if config.translate_prompt_path.is_empty() {
            BUNDLED_TRANSLATE_PROMPT.to_string()
        } else {
            std::fs::read_to_string(&config.translate_prompt_path).unwrap_or_else(|e| {
                eprintln!(
                    "[redpen] cannot read translate prompt {}: {e}; using the bundled one",
                    config.translate_prompt_path
                );
                BUNDLED_TRANSLATE_PROMPT.to_string()
            })
        };
        Self { config, system_prompt, translate_prompt }
    }
}

#[derive(Clone)]
pub struct ConfigStore {
    path: PathBuf,
    inner: Arc<RwLock<Loaded>>,
}

impl ConfigStore {
    pub fn new(path: PathBuf) -> Self {
        let loaded = Loaded::load_from(&path);
        Self { path, inner: Arc::new(RwLock::new(loaded)) }
    }

    pub fn current(&self) -> Loaded {
        self.inner.read().expect("config lock poisoned").clone()
    }

    /// Re-reads from disk. Returns `Some((old, new))` only when something actually changed.
    ///
    /// Content comparison, not event counting: one save fires several fs events, and an
    /// editor writing a temp file and renaming it over the target fires more still. Doing
    /// the cheap re-read and diffing the result is simpler than debouncing, and it cannot
    /// miss a change the way a time window can.
    pub fn reload(&self) -> Option<(Loaded, Loaded)> {
        let fresh = Loaded::load_from(&self.path);
        let mut guard = self.inner.write().expect("config lock poisoned");
        if *guard == fresh {
            return None;
        }
        let old = std::clone::Clone::clone(&*guard);
        *guard = fresh.clone();
        Some((old, fresh))
    }

    fn dirs_to_watch(&self) -> Vec<PathBuf> {
        let mut dirs = Vec::new();
        if let Some(d) = self.path.parent() {
            dirs.push(d.to_path_buf());
        }
        let config = self.current().config;
        for prompt in [config.system_prompt_path, config.translate_prompt_path] {
            if prompt.is_empty() {
                continue;
            }
            if let Some(d) = Path::new(&prompt).parent() {
                if d.exists() && !dirs.contains(&d.to_path_buf()) {
                    dirs.push(d.to_path_buf());
                }
            }
        }
        dirs
    }
}

/// Watch config.json and the prompt file, calling `on_change(old, new)` when either really
/// changes.
///
/// Watches the *directories*, not the files. Editors overwhelmingly save by writing a temp
/// file and renaming it over the target — a watch on the file itself follows the old inode
/// and goes silent after the first save.
#[cfg(target_os = "macos")]
pub fn watch<F>(store: ConfigStore, on_change: F) -> notify::Result<()>
where
    F: Fn(&Loaded, &Loaded) + Send + 'static,
{
    use notify::{RecursiveMode, Watcher};

    let (tx, rx) = std::sync::mpsc::channel();
    let mut watcher = notify::recommended_watcher(move |res| { let _ = tx.send(res); })?;

    let mut watched: HashSet<PathBuf> = HashSet::new();
    for dir in store.dirs_to_watch() {
        if watcher.watch(&dir, RecursiveMode::NonRecursive).is_ok() {
            watched.insert(dir);
        }
    }

    std::thread::spawn(move || {
        let mut watcher = watcher; // keep alive for the life of the thread
        while rx.recv().is_ok() {
            let Some((old, new)) = store.reload() else { continue };
            // The prompt may now live somewhere else entirely.
            for dir in store.dirs_to_watch() {
                if !watched.contains(&dir) && watcher.watch(&dir, RecursiveMode::NonRecursive).is_ok() {
                    watched.insert(dir);
                }
            }
            on_change(&old, &new);
        }
    });
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    fn tmp(name: &str) -> PathBuf {
        static N: AtomicUsize = AtomicUsize::new(0);
        let d = std::env::temp_dir().join(format!(
            "redpen-{}-{}-{}", name, std::process::id(), N.fetch_add(1, Ordering::SeqCst)
        ));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn critique_works_with_no_setup() {
        let d = tmp("critique-default");
        let p = d.join("config.json");
        std::fs::write(&p, r#"{"api_key":"sk-test"}"#).unwrap();
        let l = Loaded::load_from(&p);
        assert!(l.config.system_prompt_path.is_empty());
        assert_eq!(l.system_prompt, BUNDLED_CRITIQUE_PROMPT);
        assert!(!l.system_prompt.trim().is_empty());
    }

    #[test]
    fn the_default_config_gets_the_bundled_critique_prompt() {
        let l = Loaded::load_from(&tmp("critique-missing").join("config.json"));
        assert_eq!(l.system_prompt, BUNDLED_CRITIQUE_PROMPT);
    }

    #[test]
    fn an_unreadable_critique_prompt_falls_back_to_the_bundled_one() {
        let d = tmp("critique-unreadable");
        let p = d.join("config.json");
        std::fs::write(&p, r#"{"system_prompt_path":"/nope/critique.md"}"#).unwrap();
        assert_eq!(Loaded::load_from(&p).system_prompt, BUNDLED_CRITIQUE_PROMPT);
    }

    #[test]
    fn translation_works_with_no_setup() {
        let d = tmp("translate-default");
        let p = d.join("config.json");
        std::fs::write(&p, r#"{"api_key":"sk-test"}"#).unwrap();
        let l = Loaded::load_from(&p);
        assert_eq!(l.config.translate_model, "claude-sonnet-5");
        assert_eq!(l.config.translate_effort, "low");
        assert_eq!(l.translate_prompt, BUNDLED_TRANSLATE_PROMPT);
        assert!(l.translate_prompt.contains("---"), "the bundled prompt carries the notes contract");
    }

    #[test]
    fn translate_prompt_path_overrides_the_bundled_prompt() {
        let d = tmp("translate-override");
        let prompt = d.join("mine.md");
        std::fs::write(&prompt, "MY TRANSLATE PROMPT").unwrap();
        let p = d.join("config.json");
        std::fs::write(&p, format!(r#"{{"translate_prompt_path":"{}"}}"#, prompt.display())).unwrap();
        assert_eq!(Loaded::load_from(&p).translate_prompt, "MY TRANSLATE PROMPT");
    }

    #[test]
    fn an_unreadable_translate_prompt_falls_back_to_the_bundled_one() {
        let d = tmp("translate-missing");
        let p = d.join("config.json");
        std::fs::write(&p, r#"{"translate_prompt_path":"/nope/translate.md"}"#).unwrap();
        assert_eq!(Loaded::load_from(&p).translate_prompt, BUNDLED_TRANSLATE_PROMPT);
    }

    #[test]
    fn editing_the_translate_prompt_counts_as_a_change() {
        let d = tmp("translate-reload");
        let prompt = d.join("t.md");
        std::fs::write(&prompt, "v1").unwrap();
        let p = d.join("config.json");
        std::fs::write(&p, format!(r#"{{"translate_prompt_path":"{}"}}"#, prompt.display())).unwrap();
        let store = ConfigStore::new(p);
        assert!(store.dirs_to_watch().contains(&d), "its directory must be watched");
        std::fs::write(&prompt, "v2").unwrap();
        let (_, new) = store.reload().expect("a prompt edit is a change");
        assert_eq!(new.translate_prompt, "v2");
    }

    #[test]
    fn missing_file_gives_defaults() {
        let c = Config::load_from(&tmp("missing").join("nope.json"));
        assert_eq!(c, Config::default());
        assert_eq!(c.hotkey, "Alt+Cmd+E");
    }

    #[test]
    fn partial_json_fills_the_rest_from_defaults() {
        let d = tmp("partial");
        let p = d.join("config.json");
        std::fs::write(&p, r#"{"api_key":"sk-test"}"#).unwrap();
        let c = Config::load_from(&p);
        assert_eq!(c.api_key, "sk-test");
        assert_eq!(c.model, "claude-sonnet-5", "missing keys must not blank out defaults");
        assert_eq!(c.hotkey, "Alt+Cmd+E");
        assert_eq!(c.font_size, 15, "an older config without font_size still works");
        assert_eq!(c.correction_style, "pen", "an older config without correction_style still works");
    }

    #[test]
    fn update_endpoint_defaults_and_can_be_turned_off() {
        let d = tmp("update");
        let p = d.join("config.json");
        std::fs::write(&p, r#"{"api_key":"sk-test"}"#).unwrap();
        assert!(
            Config::load_from(&p).update_endpoint.contains("releases"),
            "a config written before updates existed still gets an endpoint"
        );

        // An explicit empty string is how you switch update checks off.
        std::fs::write(&p, r#"{"update_endpoint":""}"#).unwrap();
        assert_eq!(Config::load_from(&p).update_endpoint, "");
    }

    #[test]
    fn malformed_json_degrades_to_defaults_instead_of_failing() {
        let d = tmp("bad");
        let p = d.join("config.json");
        std::fs::write(&p, "{ this is not json ").unwrap();
        assert_eq!(Config::load_from(&p), Config::default());
    }

    #[test]
    fn ensure_exists_writes_once_and_does_not_clobber() {
        let d = tmp("ensure");
        let p = d.join("config.json");
        Config::ensure_exists(&p).unwrap();
        std::fs::write(&p, r#"{"api_key":"mine"}"#).unwrap();
        Config::ensure_exists(&p).unwrap();
        assert_eq!(Config::load_from(&p).api_key, "mine", "must never overwrite a real config");
    }

    #[test]
    fn loaded_resolves_the_prompt_file() {
        let d = tmp("prompt");
        let prompt = d.join("critique.md");
        std::fs::write(&prompt, "# the prompt").unwrap();
        let p = d.join("config.json");
        std::fs::write(&p, format!(r#"{{"system_prompt_path":"{}"}}"#, prompt.display())).unwrap();
        assert_eq!(Loaded::load_from(&p).system_prompt, "# the prompt");
    }

    #[test]
    fn reload_reports_a_change_once_and_then_stays_quiet() {
        let d = tmp("reload");
        let p = d.join("config.json");
        std::fs::write(&p, r#"{"hotkey":"Alt+Cmd+E"}"#).unwrap();
        let store = ConfigStore::new(p.clone());

        assert!(store.reload().is_none(), "no edit, no change");

        std::fs::write(&p, r#"{"hotkey":"Alt+Cmd+R"}"#).unwrap();
        let (old, new) = store.reload().expect("edit must be seen");
        assert_eq!(old.config.hotkey, "Alt+Cmd+E");
        assert_eq!(new.config.hotkey, "Alt+Cmd+R");
        assert_eq!(store.current().config.hotkey, "Alt+Cmd+R");

        // The duplicate fs events a single save produces must not re-fire.
        assert!(store.reload().is_none(), "same content must not look like a change");
    }

    #[test]
    fn editing_only_the_prompt_file_counts_as_a_change() {
        let d = tmp("promptedit");
        let prompt = d.join("critique.md");
        std::fs::write(&prompt, "v1").unwrap();
        let p = d.join("config.json");
        std::fs::write(&p, format!(r#"{{"system_prompt_path":"{}"}}"#, prompt.display())).unwrap();
        let store = ConfigStore::new(p);
        assert!(store.reload().is_none());

        std::fs::write(&prompt, "v2").unwrap();
        let (old, new) = store.reload().expect("a prompt edit is a config change");
        assert_eq!(old.system_prompt, "v1");
        assert_eq!(new.system_prompt, "v2");
    }

    #[test]
    fn edit_never_touches_a_broken_config() {
        let p = tmp("edit-broken").join("config.json");
        for bad in ["{\"api_key\": \"k\",}", "[]", "{\"font_size\": \"big\"}"] {
            std::fs::write(&p, bad).unwrap();
            assert!(edit(&p, |c| c.insert("x".into(), 1.into()).is_none()).is_err(), "{bad}");
            assert_eq!(std::fs::read_to_string(&p).unwrap(), bad);
        }
        assert!(edit(&tmp("edit-none").join("config.json"), |_| true).is_err(), "no file, no config made up");
    }

    #[cfg(unix)]
    #[test]
    fn edit_keeps_permissions_links_and_leaves_no_litter() {
        use std::os::unix::fs::PermissionsExt;
        let (d, dots) = (tmp("edit-link"), tmp("edit-dots"));
        let (link, real) = (d.join("config.json"), dots.join("redpen.json"));
        std::fs::write(&real, "{\"api_key\": \"k\"}").unwrap();
        std::fs::set_permissions(&real, std::fs::Permissions::from_mode(0o600)).unwrap();
        std::os::unix::fs::symlink(&real, &link).unwrap();
        assert_eq!(edit(&link, |c| c.insert("font_size".into(), 15.into()).is_none()), Ok(true));
        assert!(std::fs::symlink_metadata(&link).unwrap().file_type().is_symlink());
        assert_eq!(std::fs::metadata(&real).unwrap().permissions().mode() & 0o777, 0o600);
        assert_eq!(Config::load_from(&link).api_key, "k");
        assert_eq!(std::fs::read_dir(&dots).unwrap().count(), 1, "no temp file left");
    }
}
