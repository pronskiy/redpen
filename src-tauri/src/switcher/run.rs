//! The switcher in the keystroke path: the tap, fixes, the text-field cache and the
//! watchdog (G2.2–G2.5).
//!
//! Threads and what each may do:
//! - **tap** (`redpen-switcher-tap`): its own `CFRunLoop` and the event-tap callback. It
//!   reads caches and atomics, decides, and posts keys. It never calls Accessibility and
//!   never touches a file; the only thing it waits for is the main thread switching the
//!   layout during a fix, bounded.
//! - **main**: Text Input Sources, which abort the process on any other thread (G1.1). The
//!   layout switch, the current-layout cache and the app-switch observer live here.
//! - **focus**: asks Accessibility whether a text field has focus, and caches the answer.
//! - **chores**: the journal, words learned (into config.json), log lines from the tap.
//! - **watchdog**: every 2 s checks the tap is alive and enabled, re-creates it if not, and
//!   names any quiet state in the tray (bug 2).

use super::detect::Lists;
use super::engine::{allowed, mode_for, plan_convert, plan_symbols, plan_word, Context, Mode, Plan};
use super::keys::{Action, Event, Keys, Letters, Placer, Target, Which, BACKSPACE, CAPS, COMMAND, CONTROL, OPTION, SHIFT};
use super::layout::{current_id, enabled_pair, select, Key, Pair, Script};
use super::spell::MacSpeller;
use super::learn::{from_convert, from_word, Lesson};
use super::{debug_log_path, exceptions_path, journal_path, parse_exceptions, save_lessons, settle, taught, Settings};
use std::cell::RefCell;
use std::ffi::c_void;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicU8, Ordering};
use std::sync::{mpsc, Arc, Condvar, Mutex, OnceLock};
use std::time::{Duration, Instant, SystemTime};

// ---- CoreGraphics, CoreFoundation, libdispatch, HIToolbox ------------------------------

type Ref = *mut c_void;
type TapCallback = extern "C" fn(proxy: Ref, kind: u32, event: Ref, info: Ref) -> Ref;

#[link(name = "CoreGraphics", kind = "framework")]
extern "C" {
    fn CGEventTapCreate(tap: u32, place: u32, options: u32, mask: u64, callback: TapCallback, info: Ref) -> Ref;
    fn CGEventTapEnable(tap: Ref, enable: bool);
    fn CGEventTapIsEnabled(tap: Ref) -> bool;
    fn CGEventGetIntegerValueField(event: Ref, field: u32) -> i64;
    fn CGEventSetIntegerValueField(event: Ref, field: u32, value: i64);
    fn CGEventGetFlags(event: Ref) -> u64;
    fn CGEventSetFlags(event: Ref, flags: u64);
    fn CGEventKeyboardGetUnicodeString(event: Ref, max: usize, actual: *mut usize, chars: *mut u16);
    fn CGEventKeyboardSetUnicodeString(event: Ref, len: usize, chars: *const u16);
    fn CGEventCreateKeyboardEvent(source: Ref, key: u16, down: bool) -> Ref;
    fn CGEventSourceCreate(state: i32) -> Ref;
    fn CGEventPost(tap: u32, event: Ref);
}

#[link(name = "CoreFoundation", kind = "framework")]
extern "C" {
    static kCFRunLoopCommonModes: Ref;
    fn CFMachPortCreateRunLoopSource(allocator: Ref, port: Ref, order: isize) -> Ref;
    fn CFMachPortInvalidate(port: Ref);
    fn CFMachPortIsValid(port: Ref) -> bool;
    fn CFRunLoopGetCurrent() -> Ref;
    fn CFRunLoopAddSource(rl: Ref, source: Ref, mode: Ref);
    fn CFRunLoopRun();
    fn CFRunLoopStop(rl: Ref);
    fn CFRelease(cf: *const c_void);
    fn CFStringCreateWithCString(allocator: Ref, s: *const std::ffi::c_char, encoding: u32) -> Ref;
    fn CFNotificationCenterGetDistributedCenter() -> Ref;
    fn CFNotificationCenterAddObserver(
        center: Ref,
        observer: *const c_void,
        callback: NotifyCallback,
        name: *const c_void,
        object: *const c_void,
        suspension: isize,
    );
}

type NotifyCallback = extern "C" fn(center: Ref, observer: Ref, name: *const c_void, object: *const c_void, info: *const c_void);
const UTF8: u32 = 0x0800_0100;
/// `CFNotificationSuspensionBehaviorDeliverImmediately`.
const DELIVER_IMMEDIATELY: isize = 4;

extern "C" {
    static _dispatch_main_q: u8;
    fn dispatch_async_f(queue: *const u8, context: Ref, work: extern "C" fn(Ref));
    fn pthread_main_np() -> i32;
}

#[link(name = "Carbon", kind = "framework")]
extern "C" {
    fn IsSecureEventInputEnabled() -> bool;
}

#[link(name = "ApplicationServices", kind = "framework")]
extern "C" {
    fn AXIsProcessTrusted() -> bool;
}

const HID_TAP: u32 = 0;
const SESSION_TAP: u32 = 1;
const HEAD_INSERT: u32 = 0;
const ACTIVE: u32 = 0;
const PRIVATE_STATE: i32 = -1;

const LEFT_MOUSE_DOWN: u32 = 1;
const RIGHT_MOUSE_DOWN: u32 = 3;
const KEY_DOWN: u32 = 10;
const FLAGS_CHANGED: u32 = 12;
const DISABLED_BY_TIMEOUT: u32 = 0xFFFF_FFFE;
const DISABLED_BY_USER_INPUT: u32 = 0xFFFF_FFFF;
const MASK: u64 = (1 << KEY_DOWN) | (1 << FLAGS_CHANGED) | (1 << LEFT_MOUSE_DOWN) | (1 << RIGHT_MOUSE_DOWN);

const FIELD_KEYCODE: u32 = 9;
const FIELD_USER_DATA: u32 = 42;
/// Stamped on every event we post, so we never act on our own keys.
const OURS: i64 = 0x7265_6470_656e; // "redpen"

// ---- state ------------------------------------------------------------------------------

/// What the tray says about the switcher.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Status {
    Off,
    On,
    /// Accessibility isn't granted; retried every few seconds.
    NoPermission,
    /// The enabled layouts aren't one Latin and one Cyrillic.
    Unsupported(String),
    /// A password field has the keyboard; macOS hides keys from every tap meanwhile.
    SecureInput,
    /// The tap could not be created.
    Failed(String),
}

impl Status {
    pub fn label(&self) -> String {
        match self {
            Status::Off | Status::On => "Layout Switcher".into(),
            Status::NoPermission => "Layout Switcher — needs Accessibility".into(),
            Status::Unsupported(why) => format!("Layout Switcher — {why}"),
            Status::SecureInput => "Layout Switcher — paused in a password field".into(),
            Status::Failed(why) => format!("Layout Switcher — stopped: {why}"),
        }
    }
}

struct Tap {
    port: usize,
    runloop: usize,
}

static ENABLED: AtomicBool = AtomicBool::new(false);
static TAP: Mutex<Option<Tap>> = Mutex::new(None);
static PAIR: Mutex<Option<Arc<Pair>>> = Mutex::new(None);
static SETTINGS: Mutex<Option<Arc<Settings>>> = Mutex::new(None);
/// The words the user decided about: config.json and what was learned, rebuilt by the chores
/// thread.
static LISTS: Mutex<Option<Arc<Lists>>> = Mutex::new(None);
static STATUS: Mutex<Status> = Mutex::new(Status::Off);
type OnStatus = Box<dyn Fn(&Status) + Send + Sync>;
static ON_STATUS: OnceLock<OnStatus> = OnceLock::new();
static CHORES: OnceLock<Mutex<mpsc::Sender<Chore>>> = OnceLock::new();

/// The layout in use, kept by the main thread: 0 other, 1 Latin, 2 Cyrillic.
static CURRENT: AtomicU8 = AtomicU8::new(0);
/// When the switcher last switched the layout itself, for the debug log.
static SWITCHED_MS: AtomicU64 = AtomicU64::new(0);
/// The frontmost app's bundle id and its mode.
static FRONT: Mutex<String> = Mutex::new(String::new());
static MODE: AtomicU8 = AtomicU8::new(0);
static APP_SWITCHED: AtomicBool = AtomicBool::new(false);
/// 0 unknown, 1 a text field, 2 something else.
static FOCUS: AtomicU8 = AtomicU8::new(0);
static FOCUS_ASKED_MS: AtomicU64 = AtomicU64::new(0);
/// The focused element's role behind `FOCUS`, for the debug log.
static FOCUS_ROLE: Mutex<String> = Mutex::new(String::new());
static FOCUS_WAKE: (Mutex<Option<Duration>>, Condvar) = (Mutex::new(None), Condvar::new());

fn enc_script(s: Script) -> u8 {
    match s {
        Script::Other => 0,
        Script::Latin => 1,
        Script::Cyrillic => 2,
    }
}
fn dec_script(v: u8) -> Script {
    match v {
        1 => Script::Latin,
        2 => Script::Cyrillic,
        _ => Script::Other,
    }
}
fn enc_mode(m: Mode) -> u8 {
    match m {
        Mode::Auto => 0,
        Mode::Manual => 1,
        Mode::Off => 2,
        Mode::Trust => 3,
    }
}
fn dec_mode(v: u8) -> Mode {
    match v {
        1 => Mode::Manual,
        2 => Mode::Off,
        3 => Mode::Trust,
        _ => Mode::Auto,
    }
}

fn now_ms() -> u64 {
    SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0)
}

fn settings() -> Arc<Settings> {
    SETTINGS.lock().unwrap().clone().expect("switcher initialised")
}

fn set_status(s: Status) {
    let mut cur = STATUS.lock().unwrap();
    if *cur == s {
        return;
    }
    *cur = s.clone();
    drop(cur);
    log(format!("{s:?}"));
    if let Some(f) = ON_STATUS.get() {
        f(&s);
    }
}

pub fn status() -> Status {
    STATUS.lock().unwrap().clone()
}

// ---- main-thread hop --------------------------------------------------------------------

extern "C" fn run_boxed(ctx: Ref) {
    let job = unsafe { Box::from_raw(ctx as *mut Box<dyn FnOnce() + Send>) };
    let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(job));
}

/// Run `f` on the main thread and wait up to `timeout` for its answer.
fn on_main<T: Send + 'static>(timeout: Duration, f: impl FnOnce() -> T + Send + 'static) -> Option<T> {
    if unsafe { pthread_main_np() } != 0 {
        return Some(f());
    }
    let (tx, rx) = mpsc::sync_channel(1);
    let job: Box<dyn FnOnce() + Send> = Box::new(move || {
        let _ = tx.send(f());
    });
    let ctx = Box::into_raw(Box::new(job)) as Ref;
    unsafe { dispatch_async_f(&_dispatch_main_q, ctx, run_boxed) };
    rx.recv_timeout(timeout).ok()
}

// ---- chores -----------------------------------------------------------------------------

enum Chore {
    Log(String),
    Journal(String),
    Learn(Lesson),
    Reload,
}

fn chore(c: Chore) {
    if let Some(tx) = CHORES.get() {
        let _ = tx.lock().unwrap().send(c);
    }
}

fn log(s: String) {
    chore(Chore::Log(s));
}

/// The journal keeps this many entries.
const JOURNAL_KEEP: usize = 1000;

fn chores(rx: mpsc::Receiver<Chore>, dir: PathBuf) {
    let journal = journal_path(&dir);
    let config = dir.join("config.json");
    let debug = debug_log_path(&dir);
    trim_journal(&journal);
    trim_journal(&debug);
    let mut written = 0usize;
    let mut noted = 0usize;
    // What config.json could not take, because it is broken right now: it counts until quit.
    let mut unsaved: Vec<Lesson> = Vec::new();
    import_exceptions(&dir, &config, &mut unsaved);
    rebuild_lists(&unsaved);
    loop {
        match rx.recv_timeout(Duration::from_secs(2)) {
            Ok(Chore::Log(s)) => {
                eprintln!("[redpen] switcher: {s}");
                if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(&debug) {
                    let _ = writeln!(f, "{}\t{s}", humantime(SystemTime::now()));
                }
                noted += 1;
                if noted.is_multiple_of(200) {
                    trim_journal(&debug);
                }
            }
            Ok(Chore::Journal(line)) => {
                if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(&journal) {
                    let _ = writeln!(f, "{line}");
                }
                written += 1;
                if written.is_multiple_of(200) {
                    trim_journal(&journal);
                }
            }
            Ok(Chore::Learn(lesson)) => {
                let lesson = settle(&dir, lesson);
                log(format!("learned: {lesson:?}"));
                remember(&config, vec![lesson], &mut unsaved);
                rebuild_lists(&unsaved);
            }
            Ok(Chore::Reload) => rebuild_lists(&unsaved),
            Err(mpsc::RecvTimeoutError::Timeout) => {}
            Err(mpsc::RecvTimeoutError::Disconnected) => return,
        }
    }
}

fn rebuild_lists(unsaved: &[Lesson]) {
    let lists = SETTINGS.lock().unwrap().as_ref().map(|s| taught(&s.lists, unsaved)).unwrap_or_default();
    *LISTS.lock().unwrap() = Some(Arc::new(lists));
}

/// Into config.json, and into the settings in use without waiting for its watcher. Lessons an
/// earlier failure left behind go along.
fn remember(config: &Path, lessons: Vec<Lesson>, unsaved: &mut Vec<Lesson>) {
    unsaved.extend(lessons);
    match save_lessons(config, unsaved) {
        Ok(_) => {
            let mut settings = SETTINGS.lock().unwrap();
            if let Some(s) = settings.as_mut() {
                let lists = taught(&s.lists, unsaved);
                Arc::make_mut(s).lists = lists;
            }
            unsaved.clear();
        }
        Err(e) => log(format!("not written to config.json, kept until quit: {e}")),
    }
}

/// Words undone in 0.1.6–0.1.8 sit in their own file: move them to config.json, once.
fn import_exceptions(dir: &Path, config: &Path, unsaved: &mut Vec<Lesson>) {
    let old = exceptions_path(dir);
    let Ok(text) = std::fs::read_to_string(&old) else { return };
    let lessons = parse_exceptions(&text).into_iter().map(|typed| Lesson::Never { typed, other: String::new() }).collect();
    remember(config, lessons, unsaved);
    if unsaved.is_empty() {
        let _ = std::fs::rename(&old, old.with_extension("old.txt"));
        log("moved switcher-exceptions.txt into config.json".into());
    }
}

fn trim_journal(path: &PathBuf) {
    let Ok(text) = std::fs::read_to_string(path) else { return };
    let lines: Vec<&str> = text.lines().collect();
    if lines.len() > JOURNAL_KEEP {
        let _ = std::fs::write(path, lines[lines.len() - JOURNAL_KEEP..].join("\n") + "\n");
    }
}

fn journal(kind: &str, plan: &Plan) {
    let app = FRONT.lock().unwrap().clone();
    let stamp = humantime(SystemTime::now());
    chore(Chore::Journal(format!("{stamp}\t{app}\t{kind}\t{}\t{}", plan.before.trim_end(), plan.after.trim_end())));
}

/// Local time is not worth a dependency here: seconds since the epoch, UTC, ISO-ish.
fn humantime(t: SystemTime) -> String {
    let secs = t.duration_since(SystemTime::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    let (days, rem) = (secs / 86_400, secs % 86_400);
    // Civil date from days since 1970-01-01 (Howard Hinnant's algorithm).
    let z = days as i64 + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!("{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z", rem / 3600, rem / 60 % 60, rem % 60)
}

// ---- focus ------------------------------------------------------------------------------

/// Ask for a fresh answer after `delay` (a click lands before the app has moved focus).
fn ask_focus(delay: Duration) {
    let (lock, cv) = &FOCUS_WAKE;
    let mut want = lock.lock().unwrap();
    *want = Some(want.map_or(delay, |d| d.min(delay)));
    cv.notify_one();
}

fn focus_worker() {
    let (lock, cv) = &FOCUS_WAKE;
    let mut last_app = String::new();
    loop {
        let delay = {
            let mut want = lock.lock().unwrap();
            while want.is_none() {
                want = cv.wait(want).unwrap();
            }
            want.take().unwrap()
        };
        std::thread::sleep(delay);
        if !ENABLED.load(Ordering::Relaxed) {
            continue;
        }
        let (text, role) = super::focus::focus_is_text();
        FOCUS.store(
            match text {
                None => 0,
                Some(true) => 1,
                Some(false) => 2,
            },
            Ordering::Relaxed,
        );
        FOCUS_ASKED_MS.store(now_ms(), Ordering::Relaxed);
        *FOCUS_ROLE.lock().unwrap() = role.clone();
        // One line per app, so the log says how each one answers (Telegram, G2.4).
        let app = FRONT.lock().unwrap().clone();
        if app != last_app {
            log(format!("focus in {app}: {text:?} ({role})"));
            last_app = app;
        }
    }
}

// ---- the tap ----------------------------------------------------------------------------

/// What the tap thread keeps for itself: not `Send`, so not in a static.
struct Local {
    keys: Keys,
    speller: MacSpeller,
    source: Ref,
    pair: Arc<Pair>,
    placer: Placer,
    /// Letters in the current run of disagreement, and when it was last logged.
    off_letters: u32,
    off_logged_ms: u64,
}

thread_local! {
    static LOCAL: RefCell<Option<Local>> = const { RefCell::new(None) };
}

extern "C" fn callback(_proxy: Ref, kind: u32, event: Ref, _info: Ref) -> Ref {
    if kind == DISABLED_BY_TIMEOUT || kind == DISABLED_BY_USER_INPUT {
        let port = TAP.lock().unwrap().as_ref().map(|t| t.port);
        if let Some(port) = port {
            unsafe { CGEventTapEnable(port as Ref, true) };
        }
        log(format!("tap was disabled ({}), enabled again", if kind == DISABLED_BY_TIMEOUT { "timeout" } else { "user input" }));
        return event;
    }
    let pass = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| on_event(kind, event))).unwrap_or_else(|_| {
        LOCAL.with(|l| {
            if let Ok(mut l) = l.try_borrow_mut() {
                if let Some(l) = l.as_mut() {
                    l.keys.reset();
                }
            }
        });
        log("the tap callback panicked; the event went through".into());
        true
    });
    if pass {
        event
    } else {
        std::ptr::null_mut()
    }
}

fn on_event(kind: u32, event: Ref) -> bool {
    if unsafe { CGEventGetIntegerValueField(event, FIELD_USER_DATA) } == OURS || !ENABLED.load(Ordering::Relaxed) {
        return true;
    }
    LOCAL.with(|cell| match cell.borrow_mut().as_mut() {
        Some(local) => local.on_event(kind, event),
        None => true,
    })
}

/// The one character a key event carries, if it is one.
fn char_of(event: Ref) -> Option<char> {
    let mut buf = [0u16; 4];
    let mut n = 0usize;
    unsafe { CGEventKeyboardGetUnicodeString(event, buf.len(), &mut n, buf.as_mut_ptr()) };
    let mut chars = char::decode_utf16(buf[..n.min(buf.len())].iter().copied());
    match (chars.next(), chars.next()) {
        (Some(Ok(c)), None) => Some(c),
        _ => None,
    }
}

impl Local {
    fn new(pair: Arc<Pair>) -> Self {
        Self {
            keys: Keys::new(settings().gesture),
            speller: MacSpeller::new(),
            source: unsafe { CGEventSourceCreate(PRIVATE_STATE) },
            pair,
            placer: Placer::default(),
            off_letters: 0,
            off_logged_ms: 0,
        }
    }

    fn on_event(&mut self, kind: u32, event: Ref) -> bool {
        let at = Instant::now();
        let settings = settings();
        if self.keys.gesture() != settings.gesture {
            self.keys.set_gesture(settings.gesture);
        }
        if APP_SWITCHED.swap(false, Ordering::Relaxed) {
            self.keys.handle(Event::AppSwitched, at, &*self.pair);
        }
        let mode = dec_mode(MODE.load(Ordering::Relaxed));
        if mode == Mode::Off {
            self.keys.reset();
            return true;
        }
        match kind {
            LEFT_MOUSE_DOWN | RIGHT_MOUSE_DOWN => {
                self.keys.handle(Event::MouseDown, at, &*self.pair);
                ask_focus(Duration::from_millis(80));
                true
            }
            FLAGS_CHANGED => {
                let code = unsafe { CGEventGetIntegerValueField(event, FIELD_KEYCODE) } as u16;
                let flags = unsafe { CGEventGetFlags(event) };
                if let Action::Convert(target) = self.keys.handle(Event::FlagsChanged { code, flags }, at, &*self.pair) {
                    self.convert(target, &settings);
                }
                // A modifier always goes through: holding one back would leave it stuck.
                true
            }
            KEY_DOWN => {
                let code = unsafe { CGEventGetIntegerValueField(event, FIELD_KEYCODE) } as u16;
                let flags = unsafe { CGEventGetFlags(event) };
                let layout = self.layout_of(event, code, flags);
                if now_ms().saturating_sub(FOCUS_ASKED_MS.load(Ordering::Relaxed)) > 500 {
                    FOCUS_ASKED_MS.store(now_ms(), Ordering::Relaxed);
                    ask_focus(Duration::ZERO);
                }
                let lists = LISTS.lock().unwrap().clone().unwrap_or_default();
                let focus = match FOCUS.load(Ordering::Relaxed) {
                    1 => Some(true),
                    2 => Some(false),
                    _ => None,
                };
                match self.keys.handle(Event::KeyDown { code, flags, layout }, at, &*self.pair) {
                    Action::Word(typed) => {
                        if let Some(lesson) = from_word(&typed, &*self.pair, &lists, &self.speller) {
                            chore(Chore::Learn(lesson));
                        }
                        let ctx = Context { mode, focus_is_text: focus, lists: &lists };
                        let may = allowed(&ctx);
                        if !may && mode != Mode::Auto {
                            return true;
                        }
                        let Some(plan) = plan_word(&typed, &lists, &*self.pair, &self.speller) else { return true };
                        if !may {
                            // The misses worth reading about: a fix the focus check held back.
                            let role = FOCUS_ROLE.try_lock().map(|r| r.clone()).unwrap_or_default();
                            log(format!("held back {:?} → {:?}: focus {focus:?} ({role})", plan.before, plan.after));
                            return true;
                        }
                        if self.execute(&plan, &settings) {
                            self.keys.fixed(at, plan.with_carry);
                            journal("fix", &plan);
                            // The boundary key was replayed with the word.
                            false
                        } else {
                            true
                        }
                    }
                    Action::Symbols(pair) => {
                        if !allowed(&Context { mode, focus_is_text: focus, lists: &lists }) {
                            return true;
                        }
                        let plan = plan_symbols(&pair, &*self.pair);
                        if self.execute(&plan, &settings) {
                            self.keys.symbols_fixed(at, pair);
                            journal("symbols", &plan);
                            // The second key was replayed with the first.
                            false
                        } else {
                            true
                        }
                    }
                    Action::Convert(target) => {
                        self.convert(target, &settings);
                        true
                    }
                    Action::None => true,
                }
            }
            _ => true,
        }
    }

    /// The layout a key was typed in: `Placer` weighs the main thread's record of the current
    /// layout against the character the event carries.
    fn layout_of(&mut self, event: Ref, code: u16, flags: u64) -> Script {
        let current = dec_script(CURRENT.load(Ordering::Relaxed));
        if flags & (COMMAND | CONTROL | OPTION) != 0 {
            // A shortcut types nothing, and with ⌘ the Russian layout gives Latin characters.
            return current;
        }
        let key = Key { code, shift: flags & SHIFT != 0, caps: flags & CAPS != 0 };
        let by_char = if self.pair.is_letter(key) { char_of(event).and_then(|c| self.pair.script_by_char(key, c)) } else { None };
        let was_off = self.placer.off();
        let layout = self.placer.place(current, by_char);
        if by_char.is_none_or(|s| s == current) {
            if was_off && !self.placer.off() {
                log(format!("layouts agree again after {} letters", self.off_letters));
            }
            return layout;
        }
        self.off_letters = if was_off { self.off_letters + 1 } else { 1 };
        // The first letter of a run, then at most one line in 5 s, and without the character:
        // a line per key would write down everything typed.
        let now = now_ms();
        let run_starts = !was_off && self.placer.off();
        if run_starts || now.saturating_sub(self.off_logged_ms) >= 5_000 {
            self.off_logged_ms = now;
            let since = match SWITCHED_MS.load(Ordering::Relaxed) {
                0 => "before any switch of ours".into(),
                at => format!("{} ms after our last switch", now.saturating_sub(at)),
            };
            log(format!("layout disagreement: record {current:?}, by character {by_char:?}, {since}"));
        }
        // Or the record is behind: have the main thread read the layout again, not waiting.
        refresh_current_soon();
        layout
    }

    fn convert(&mut self, target: Target, settings: &Settings) {
        let which = match &target {
            Target::Current(_) => Which::Current,
            _ => Which::Last,
        };
        let undo = matches!(target, Target::Last { undo: true, .. } | Target::Symbols(_));
        let Some(plan) = plan_convert(&target, &*self.pair) else {
            if target == Target::Selection {
                log("convert: nothing typed to convert (the selection comes in G3)".into());
            }
            return;
        };
        if !self.execute(&plan, settings) {
            return;
        }
        self.keys.converted(which);
        journal(if undo { "undo" } else { "convert" }, &plan);
        let lists = LISTS.lock().unwrap().clone().unwrap_or_default();
        if let Some(lesson) = from_convert(&target, &*self.pair, &lists, &self.speller) {
            chore(Chore::Learn(lesson));
        }
    }

    /// Carry out a plan: switch the layout, delete, type again. `false` only when the layout
    /// could not be switched, before anything was posted.
    fn execute(&mut self, plan: &Plan, settings: &Settings) -> bool {
        // While keys arrive in another layout than the record says, the record can't tell
        // whether a switch is needed: ask for it anyway.
        let there = dec_script(CURRENT.load(Ordering::Relaxed)) == plan.switch_to && !self.placer.off();
        if !there && !switch_layout(&self.pair, plan.switch_to) {
            log(format!("could not switch to {:?}; left {:?} alone", plan.switch_to, plan.before));
            return false;
        }
        if settings.switch_ms > 0 {
            std::thread::sleep(Duration::from_millis(settings.switch_ms));
        }
        for _ in 0..plan.delete {
            self.post(Key::plain(BACKSPACE), None);
        }
        if settings.retype_ms > 0 {
            std::thread::sleep(Duration::from_millis(settings.retype_ms));
        }
        let layout = self.pair.layout(plan.render_in);
        for &key in &plan.replay {
            // The character is set on the event, so the app types it even if the layout
            // switch hasn't reached it yet.
            let c = layout.and_then(|l| l.char_of(key));
            self.post(key, c);
        }
        true
    }

    fn post(&self, key: Key, c: Option<char>) {
        let flags = if key.shift { SHIFT } else { 0 } | if key.caps { CAPS } else { 0 };
        let mut utf16 = [0u16; 2];
        let text: &[u16] = match c {
            Some(c) => c.encode_utf16(&mut utf16),
            None => &[],
        };
        for down in [true, false] {
            unsafe {
                let e = CGEventCreateKeyboardEvent(self.source, key.code, down);
                if e.is_null() {
                    continue;
                }
                CGEventSetFlags(e, flags);
                if !text.is_empty() {
                    CGEventKeyboardSetUnicodeString(e, text.len(), text.as_ptr());
                }
                CGEventSetIntegerValueField(e, FIELD_USER_DATA, OURS);
                CGEventPost(SESSION_TAP, e);
                CFRelease(e);
            }
        }
    }
}

impl Drop for Local {
    fn drop(&mut self) {
        if !self.source.is_null() {
            unsafe { CFRelease(self.source) };
        }
    }
}

/// Switch the system layout on the main thread, read it back, retry: up to 5 tries, 20 ms
/// apart. Waits at most 250 ms; a late answer is cancelled so the layout can't change after
/// the fix was given up.
fn switch_layout(pair: &Pair, to: Script) -> bool {
    let Some(id) = pair.layout(to).map(|l| l.id.clone()) else { return false };
    let cancelled = Arc::new(AtomicBool::new(false));
    let c = cancelled.clone();
    let done = on_main(Duration::from_millis(250), move || {
        for _ in 0..5 {
            if c.load(Ordering::Relaxed) {
                return false;
            }
            if select(&id) && current_id().as_deref() == Some(id.as_str()) {
                CURRENT.store(enc_script(to), Ordering::Relaxed);
                SWITCHED_MS.store(now_ms(), Ordering::Relaxed);
                return true;
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        false
    });
    if done != Some(true) {
        cancelled.store(true, Ordering::Relaxed);
        return false;
    }
    true
}

fn spawn_tap(pair: Arc<Pair>) -> Result<(), String> {
    let (tx, rx) = mpsc::channel();
    std::thread::Builder::new()
        .name("redpen-switcher-tap".into())
        .spawn(move || unsafe {
            let port = CGEventTapCreate(HID_TAP, HEAD_INSERT, ACTIVE, MASK, callback, std::ptr::null_mut());
            if port.is_null() {
                let _ = tx.send(Err("macOS refused the keyboard tap".to_string()));
                return;
            }
            let source = CFMachPortCreateRunLoopSource(std::ptr::null_mut(), port, 0);
            let rl = CFRunLoopGetCurrent();
            CFRunLoopAddSource(rl, source, kCFRunLoopCommonModes);
            LOCAL.with(|l| *l.borrow_mut() = Some(Local::new(pair)));
            CGEventTapEnable(port, true);
            *TAP.lock().unwrap() = Some(Tap { port: port as usize, runloop: rl as usize });
            let _ = tx.send(Ok(()));
            CFRunLoopRun();
            CGEventTapEnable(port, false);
            CFMachPortInvalidate(port);
            CFRelease(source);
            CFRelease(port);
            LOCAL.with(|l| *l.borrow_mut() = None);
        })
        .map_err(|e| e.to_string())?;
    rx.recv_timeout(Duration::from_secs(2)).map_err(|_| "the tap thread did not start".to_string())?
}

fn stop_tap() {
    let tap = TAP.lock().unwrap().take();
    if let Some(tap) = tap {
        unsafe { CFRunLoopStop(tap.runloop as Ref) };
    }
}

/// Main thread: read the enabled layouts and the current one.
fn load_pair() -> Result<Arc<Pair>, String> {
    let pair = Arc::new(enabled_pair().map_err(|e| e.to_string())?);
    let current = current_id().map(|id| pair.script_of_id(&id)).unwrap_or(Script::Other);
    CURRENT.store(enc_script(current), Ordering::Relaxed);
    *PAIR.lock().unwrap() = Some(pair.clone());
    Ok(pair)
}

/// One start at a time: the tray and the watchdog can both ask at once, and two taps would
/// fix every word twice.
static STARTING: Mutex<()> = Mutex::new(());

/// Bring the tap up if it should be up. Never on the main thread: it can wait on main for
/// the layouts, and the tap thread's start.
fn ensure_running() {
    let _one = STARTING.lock().unwrap();
    if !ENABLED.load(Ordering::Relaxed) {
        return;
    }
    if !unsafe { AXIsProcessTrusted() } {
        stop_tap();
        set_status(Status::NoPermission);
        return;
    }
    if TAP.lock().unwrap().is_some() {
        return;
    }
    // Out of the lock first: in a `match` the guard would live through the arms, and
    // `load_pair` takes the same lock. That froze the app on the first click (G2.2).
    let cached = PAIR.lock().unwrap().clone();
    let pair = match cached {
        Some(p) => Ok(p),
        None => on_main(Duration::from_secs(2), load_pair).unwrap_or_else(|| Err("the main thread is busy".into())),
    };
    let pair = match pair {
        Ok(p) => p,
        Err(why) => {
            set_status(Status::Unsupported(why));
            return;
        }
    };
    match spawn_tap(pair) {
        Ok(()) => set_status(Status::On),
        Err(why) => set_status(Status::Failed(why)),
    }
    // Turned off while it was starting.
    if !ENABLED.load(Ordering::Relaxed) {
        stop_tap();
    }
}

fn watchdog() {
    loop {
        std::thread::sleep(Duration::from_secs(2));
        if !ENABLED.load(Ordering::Relaxed) {
            continue;
        }
        {
            let tap = TAP.lock().unwrap();
            if let Some(t) = tap.as_ref() {
                let port = t.port as Ref;
                if !unsafe { CFMachPortIsValid(port) } {
                    drop(tap);
                    log("the tap died; starting a new one".into());
                    stop_tap();
                } else if !unsafe { CGEventTapIsEnabled(port) } {
                    unsafe { CGEventTapEnable(port, true) };
                    log("the tap was off; enabled again".into());
                }
            }
        }
        ensure_running();
        if TAP.lock().unwrap().is_some() {
            let secure = on_main(Duration::from_millis(500), || unsafe { IsSecureEventInputEnabled() }).unwrap_or(false);
            set_status(if secure { Status::SecureInput } else { Status::On });
        }
    }
}

// ---- observers (main thread) ------------------------------------------------------------

/// Main thread: read the current layout into `CURRENT`.
fn refresh_current() {
    let pair = PAIR.lock().unwrap().clone();
    if let (Some(pair), Some(id)) = (pair, current_id()) {
        CURRENT.store(enc_script(pair.script_of_id(&id)), Ordering::Relaxed);
    }
}

static REFRESH_PENDING: AtomicBool = AtomicBool::new(false);

extern "C" fn refresh_on_main(_: Ref) {
    REFRESH_PENDING.store(false, Ordering::Relaxed);
    let _ = std::panic::catch_unwind(refresh_current);
}

/// From any thread, without waiting; one request in flight at a time.
fn refresh_current_soon() {
    if !REFRESH_PENDING.swap(true, Ordering::Relaxed) {
        unsafe { dispatch_async_f(&_dispatch_main_q, std::ptr::null_mut(), refresh_on_main) };
    }
}

extern "C" fn layout_changed(_: Ref, _: Ref, _: *const c_void, _: *const c_void, _: *const c_void) {
    if unsafe { pthread_main_np() } != 0 {
        let _ = std::panic::catch_unwind(refresh_current);
    } else {
        refresh_current_soon();
    }
}

fn front_app_changed(bundle: String) {
    let mode = mode_for(&bundle, &settings().apps);
    MODE.store(enc_mode(mode), Ordering::Relaxed);
    *FRONT.lock().unwrap() = bundle;
    APP_SWITCHED.store(true, Ordering::Relaxed);
    FOCUS.store(0, Ordering::Relaxed);
    ask_focus(Duration::from_millis(80));
}

fn observe() {
    use block2::RcBlock;
    use objc2_app_kit::{NSRunningApplication, NSWorkspace};
    use objc2_foundation::{NSNotification, NSOperationQueue, NSString};
    use std::ptr::NonNull;

    if let Some(front) = NSWorkspace::sharedWorkspace().frontmostApplication() {
        front_app_changed(front.bundleIdentifier().map(|s| s.to_string()).unwrap_or_default());
    }
    let switched = RcBlock::new(|note: NonNull<NSNotification>| {
        let note = unsafe { note.as_ref() };
        let bundle = unsafe {
            note.userInfo()
                .and_then(|info| info.objectForKey(&NSString::from_str("NSWorkspaceApplicationKey")))
                .and_then(|app| {
                    let app: &NSRunningApplication = &*(objc2::rc::Retained::as_ptr(&app) as *const NSRunningApplication);
                    app.bundleIdentifier()
                })
                .map(|s| s.to_string())
                .unwrap_or_default()
        };
        front_app_changed(bundle);
    });
    unsafe {
        let center = NSWorkspace::sharedWorkspace().notificationCenter();
        let token = center.addObserverForName_object_queue_usingBlock(
            Some(&NSString::from_str("NSWorkspaceDidActivateApplicationNotification")),
            None,
            Some(&NSOperationQueue::mainQueue()),
            &switched,
        );
        std::mem::forget(token);
        // Not NSDistributedNotificationCenter's block API: once the app has been active (a
        // launch, a click on the tray icon) AppKit suspends distributed notifications for
        // as long as it is inactive, which for a menu-bar app is always. A layout switched
        // by hand then went unheard, every key disagreed with the stale record, and nothing
        // was fixed until the tray menu was opened again (G2, 2026-12-22).
        let name = CFStringCreateWithCString(
            std::ptr::null_mut(),
            c"com.apple.Carbon.TISNotifySelectedKeyboardInputSourceChanged".as_ptr(),
            UTF8,
        );
        static OBSERVER: u8 = 0;
        CFNotificationCenterAddObserver(
            CFNotificationCenterGetDistributedCenter(),
            &OBSERVER as *const u8 as *const c_void,
            layout_changed,
            name,
            std::ptr::null(),
            DELIVER_IMMEDIATELY,
        );
        CFRelease(name);
    }
}

// ---- public ---------------------------------------------------------------------------

/// Once, on the main thread, at launch. Starts the helper threads; the tap itself only runs
/// while the switcher is on.
pub fn init(dir: PathBuf, settings: Settings, on_status: impl Fn(&Status) + Send + Sync + 'static) {
    *SETTINGS.lock().unwrap() = Some(Arc::new(settings));
    let _ = ON_STATUS.set(Box::new(on_status));
    let (tx, rx) = mpsc::channel();
    let _ = CHORES.set(Mutex::new(tx));
    let spawn = |name: &str, f: fn()| {
        let _ = std::thread::Builder::new().name(name.into()).spawn(f);
    };
    let _ = std::thread::Builder::new().name("redpen-switcher-chores".into()).spawn(move || chores(rx, dir));
    spawn("redpen-switcher-focus", focus_worker);
    spawn("redpen-switcher-watchdog", watchdog);
    observe();
}

/// From the tray, on the main thread. Returns at once: the tap starts on another thread,
/// and the tray hears how it went through the status callback.
pub fn set_enabled(on: bool) {
    ENABLED.store(on, Ordering::Relaxed);
    if on {
        // Layouts may have changed since the last time: read them again, here, since this
        // is the main thread.
        if let Err(why) = load_pair() {
            *PAIR.lock().unwrap() = None;
            set_status(Status::Unsupported(why));
            return;
        }
        let _ = std::thread::Builder::new().name("redpen-switcher-start".into()).spawn(ensure_running);
    } else {
        stop_tap();
        set_status(Status::Off);
    }
}

/// config.json changed.
pub fn update(settings: Settings) {
    *SETTINGS.lock().unwrap() = Some(Arc::new(settings));
    let bundle = FRONT.lock().unwrap().clone();
    MODE.store(enc_mode(mode_for(&bundle, &self::settings().apps)), Ordering::Relaxed);
    chore(Chore::Reload);
}
