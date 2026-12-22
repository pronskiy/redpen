//! Keyboard layouts: which two the switcher works between, and what a sequence of physical
//! keys reads as in each (G1.1).
//!
//! The switcher stores *keys*, not characters, because the same keys are what it replays
//! after switching. Text comes from asking the layout itself (`UCKeyTranslate`), never from a
//! hand-written table: Apple's "Russian" and "Russian – PC" put punctuation on different
//! keys, and a table would be right for one of them.

/// One physical key press, as far as text is concerned. Option, Command and Control never
/// make letters in a word, so they are not carried.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Key {
    /// Virtual keycode (`kVK_*`), layout-independent.
    pub code: u16,
    pub shift: bool,
    pub caps: bool,
}

impl Key {
    pub const fn plain(code: u16) -> Self {
        Self { code, shift: false, caps: false }
    }

    /// `modifierKeyState` for `UCKeyTranslate`: the Carbon modifier bits shifted right by 8.
    pub const fn modifier_state(self) -> u32 {
        (if self.shift { 0x02 } else { 0 }) | (if self.caps { 0x04 } else { 0 })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Script {
    Latin,
    Cyrillic,
    Other,
}

impl Script {
    /// The layout a fix switches to. `Other` has none.
    pub fn other(self) -> Script {
        match self {
            Script::Latin => Script::Cyrillic,
            Script::Cyrillic => Script::Latin,
            Script::Other => Script::Other,
        }
    }
}

/// What the letter keys of a layout produce, decided by majority so one odd key (a layout
/// that puts "ё" on the backtick) doesn't tip it.
pub fn script_of(letters: &str) -> Script {
    let (mut latin, mut cyrillic, mut total) = (0, 0, 0);
    for c in letters.chars().filter(|c| c.is_alphabetic()) {
        total += 1;
        if c.is_ascii_alphabetic() {
            latin += 1;
        } else if ('\u{0400}'..='\u{04FF}').contains(&c) {
            cyrillic += 1;
        }
    }
    if total == 0 {
        Script::Other
    } else if latin * 4 >= total * 3 {
        Script::Latin
    } else if cyrillic * 4 >= total * 3 {
        Script::Cyrillic
    } else {
        Script::Other
    }
}

/// Why the switcher can't run with the layouts that are enabled.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Unsupported {
    NoLatin,
    NoCyrillic,
    SeveralLatin(Vec<String>),
    SeveralCyrillic(Vec<String>),
    /// The system wouldn't list its input sources, or a layout had no key data.
    Unreadable,
}

impl std::fmt::Display for Unsupported {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NoLatin => write!(f, "no Latin keyboard layout is enabled"),
            Self::NoCyrillic => write!(f, "no Cyrillic keyboard layout is enabled"),
            Self::SeveralLatin(ids) => write!(f, "more than one Latin layout is enabled: {}", ids.join(", ")),
            Self::SeveralCyrillic(ids) => write!(f, "more than one Cyrillic layout is enabled: {}", ids.join(", ")),
            Self::Unreadable => write!(f, "the keyboard layouts could not be read"),
        }
    }
}

/// The Latin layout and the Cyrillic one, each with its id.
pub type Chosen<T> = ((String, T), (String, T));

/// Exactly one Latin and one Cyrillic layout, or a reason. Layouts of any other script
/// (Greek, Hebrew…) are ignored rather than refused: they don't take part, and a pair can
/// still be told apart without them. Pure, so the rule is tested without TIS.
pub fn choose<T>(layouts: Vec<(String, Script, T)>) -> Result<Chosen<T>, Unsupported> {
    let (mut latin, mut cyrillic) = (Vec::new(), Vec::new());
    for (id, script, data) in layouts {
        match script {
            Script::Latin => latin.push((id, data)),
            Script::Cyrillic => cyrillic.push((id, data)),
            Script::Other => {}
        }
    }
    match (latin.len(), cyrillic.len()) {
        (0, _) => Err(Unsupported::NoLatin),
        (_, 0) => Err(Unsupported::NoCyrillic),
        (1, 1) => Ok((latin.remove(0), cyrillic.remove(0))),
        (1, _) => Err(Unsupported::SeveralCyrillic(cyrillic.into_iter().map(|(id, _)| id).collect())),
        _ => Err(Unsupported::SeveralLatin(latin.into_iter().map(|(id, _)| id).collect())),
    }
}

/// The letter keys of an ANSI keyboard, `kVK_ANSI_A` and friends: what a layout's script is
/// judged on.
pub const LETTER_KEYS: [u16; 26] = [
    0x00, 0x0B, 0x08, 0x02, 0x0E, 0x03, 0x05, 0x04, 0x22, 0x26, 0x28, 0x25, 0x2E, 0x2D, 0x1F,
    0x23, 0x0C, 0x0F, 0x01, 0x11, 0x20, 0x09, 0x0D, 0x07, 0x10, 0x06,
];

/// Every key that can type part of a word: the letters, and the punctuation keys that are
/// letters in some Cyrillic layout (`[ ] ; ' , . \` \\` and the ISO § key, where "ё" lives
/// on one layout or another) or carry a hyphen. Digits are left out on purpose: they are
/// digits in every layout this pairs, so they never belong to a mistyped word.
pub const WORD_KEYS: [u16; 36] = [
    0x00, 0x0B, 0x08, 0x02, 0x0E, 0x03, 0x05, 0x04, 0x22, 0x26, 0x28, 0x25, 0x2E, 0x2D, 0x1F,
    0x23, 0x0C, 0x0F, 0x01, 0x11, 0x20, 0x09, 0x0D, 0x07, 0x10, 0x06, // a–z
    0x21, 0x1E, 0x29, 0x27, 0x2B, 0x2F, 0x32, 0x2A, 0x0A, // [ ] ; ' , . ` \ §
    0x1B, // -
];

#[cfg(target_os = "macos")]
pub use mac::{current_id, enabled_pair, select, Layout, Pair};

#[cfg(target_os = "macos")]
mod mac {
    use super::{choose, script_of, Key, Script, Unsupported, LETTER_KEYS, WORD_KEYS};
    use std::collections::HashMap;
    use std::ffi::c_void;

    type CFTypeRef = *const c_void;

    #[link(name = "CoreFoundation", kind = "framework")]
    extern "C" {
        fn CFArrayGetCount(array: CFTypeRef) -> isize;
        fn CFArrayGetValueAtIndex(array: CFTypeRef, idx: isize) -> CFTypeRef;
        fn CFDataGetLength(data: CFTypeRef) -> isize;
        fn CFDataGetBytePtr(data: CFTypeRef) -> *const u8;
        fn CFEqual(a: CFTypeRef, b: CFTypeRef) -> u8;
        fn CFRelease(cf: CFTypeRef);
        fn CFStringGetCString(s: CFTypeRef, buf: *mut u8, size: isize, encoding: u32) -> u8;
    }

    // Text Input Sources and `UCKeyTranslate` have no objc2 binding; these are the handful
    // of Carbon calls the switcher needs.
    #[link(name = "Carbon", kind = "framework")]
    extern "C" {
        fn TISCreateInputSourceList(properties: CFTypeRef, include_all_installed: u8) -> CFTypeRef;
        fn TISGetInputSourceProperty(source: CFTypeRef, key: CFTypeRef) -> CFTypeRef;
        fn TISCopyCurrentKeyboardInputSource() -> CFTypeRef;
        fn TISSelectInputSource(source: CFTypeRef) -> i32;
        fn LMGetKbdType() -> u8;
        fn UCKeyTranslate(
            layout: *const u8,
            virtual_key_code: u16,
            key_action: u16,
            modifier_key_state: u32,
            keyboard_type: u32,
            key_translate_options: u32,
            dead_key_state: *mut u32,
            max_string_length: usize,
            actual_string_length: *mut usize,
            unicode_string: *mut u16,
        ) -> i32;

        static kTISPropertyInputSourceType: CFTypeRef;
        static kTISTypeKeyboardLayout: CFTypeRef;
        static kTISPropertyInputSourceID: CFTypeRef;
        static kTISPropertyUnicodeKeyLayoutData: CFTypeRef;
    }

    const UTF8: u32 = 0x0800_0100;
    const KEY_ACTION_DOWN: u16 = 0;

    /// A keyboard layout with its key data copied out, so it can be used from any thread
    /// and outlives the input-source list it came from.
    pub struct Layout {
        pub id: String,
        pub script: Script,
        uchr: Vec<u8>,
        kbd_type: u32,
        /// Which key types each character, for turning text back into keys.
        reverse: HashMap<char, Key>,
    }

    impl Layout {
        fn new(id: String, uchr: Vec<u8>) -> Self {
            let kbd_type = unsafe { LMGetKbdType() } as u32;
            let mut layout = Self { id, script: Script::Other, uchr, kbd_type, reverse: HashMap::new() };
            let letters: String = LETTER_KEYS.iter().filter_map(|&c| layout.char_of(Key::plain(c))).collect();
            layout.script = script_of(&letters);
            // Plain before shifted, so a character both give (digits on some layouts) maps to
            // the plain key.
            for shift in [false, true] {
                for &code in &WORD_KEYS {
                    let key = Key { code, shift, caps: false };
                    if let Some(c) = layout.char_of(key) {
                        layout.reverse.entry(c).or_insert(key);
                    }
                }
            }
            layout
        }

        /// Any installed layout by its input-source id, enabled or not. Tests and the probe
        /// use this to get U.S. and Russian whatever the machine has switched on.
        pub fn by_id(id: &str) -> Option<Self> {
            sources(true).into_iter().find(|(sid, _)| sid == id).map(|(sid, data)| Self::new(sid, data))
        }

        /// One key on its own, with no dead-key state carried in or out.
        pub fn char_of(&self, key: Key) -> Option<char> {
            let mut dead = 0u32;
            let s = self.translate(key, &mut dead, 1);
            let mut chars = s.chars();
            match (chars.next(), chars.next()) {
                (Some(c), None) if !c.is_control() => Some(c),
                _ => None,
            }
        }

        /// What these keys type in this layout, one after another, with dead-key state
        /// carried from key to key as the system would.
        pub fn render(&self, keys: &[Key]) -> String {
            let mut dead = 0u32;
            let mut out = String::new();
            for &key in keys {
                out.push_str(&self.translate(key, &mut dead, 0));
            }
            out
        }

        /// The keys that type `text` in this layout, or `None` if a character isn't on it.
        pub fn keys_for(&self, text: &str) -> Option<Vec<Key>> {
            text.chars().map(|c| self.reverse.get(&c).copied()).collect()
        }

        fn translate(&self, key: Key, dead: &mut u32, options: u32) -> String {
            let mut buf = [0u16; 8];
            let mut len = 0usize;
            let status = unsafe {
                UCKeyTranslate(
                    self.uchr.as_ptr(),
                    key.code,
                    KEY_ACTION_DOWN,
                    key.modifier_state(),
                    self.kbd_type,
                    options,
                    dead,
                    buf.len(),
                    &mut len,
                    buf.as_mut_ptr(),
                )
            };
            if status != 0 {
                return String::new();
            }
            String::from_utf16_lossy(&buf[..len.min(buf.len())])
        }
    }

    pub struct Pair {
        pub latin: Layout,
        pub cyrillic: Layout,
        /// (keycode, shift) of every key that types a letter in either layout, or the hyphen
        /// ("кто-то"). Worked out once: the tap asks for every key.
        letters: std::collections::HashSet<(u16, bool)>,
    }

    impl Pair {
        pub fn new(latin: Layout, cyrillic: Layout) -> Self {
            let mut letters = std::collections::HashSet::new();
            for code in 0..128u16 {
                for shift in [false, true] {
                    let key = Key { code, shift, caps: false };
                    let letter = |l: &Layout| l.char_of(key).is_some_and(|c| c.is_alphabetic() || (c == '-' && !shift));
                    if letter(&latin) || letter(&cyrillic) {
                        letters.insert((code, shift));
                    }
                }
            }
            Self { latin, cyrillic, letters }
        }

        pub fn layout(&self, script: Script) -> Option<&Layout> {
            match script {
                Script::Latin => Some(&self.latin),
                Script::Cyrillic => Some(&self.cyrillic),
                Script::Other => None,
            }
        }

        pub fn script_of_id(&self, id: &str) -> Script {
            if id == self.latin.id {
                Script::Latin
            } else if id == self.cyrillic.id {
                Script::Cyrillic
            } else {
                Script::Other
            }
        }

        /// Which layout typed `c` with this key, judged from the character an event carries.
        pub fn script_of_char(&self, key: Key, c: char, likely: Script) -> Script {
            // Some keys type the same in both ("-"): that agrees with whichever is on.
            if self.layout(likely).and_then(|l| l.char_of(key)) == Some(c) {
                return likely;
            }
            if self.latin.char_of(key) == Some(c) {
                Script::Latin
            } else if self.cyrillic.char_of(key) == Some(c) {
                Script::Cyrillic
            } else {
                Script::Other
            }
        }
    }

    impl crate::switcher::keys::Letters for Pair {
        fn is_letter(&self, key: Key) -> bool {
            self.letters.contains(&(key.code, key.shift))
        }
    }

    impl crate::switcher::engine::Render for Pair {
        fn render(&self, script: Script, keys: &[Key]) -> String {
            self.layout(script).map(|l| l.render(keys)).unwrap_or_default()
        }
    }

    /// The id of the keyboard layout in use. Main thread only: Text Input Sources abort the
    /// process anywhere else.
    pub fn current_id() -> Option<String> {
        unsafe {
            let source = TISCopyCurrentKeyboardInputSource();
            if source.is_null() {
                return None;
            }
            let id = TISGetInputSourceProperty(source, kTISPropertyInputSourceID);
            let out = (!id.is_null()).then(|| cf_string(id));
            CFRelease(source);
            out
        }
    }

    /// Switch to an enabled layout by id. Main thread only.
    pub fn select(id: &str) -> bool {
        unsafe {
            let list = TISCreateInputSourceList(std::ptr::null(), 0);
            if list.is_null() {
                return false;
            }
            let mut ok = false;
            for i in 0..CFArrayGetCount(list) {
                let source = CFArrayGetValueAtIndex(list, i);
                let sid = TISGetInputSourceProperty(source, kTISPropertyInputSourceID);
                if !sid.is_null() && cf_string(sid) == id {
                    ok = TISSelectInputSource(source) == 0;
                    break;
                }
            }
            CFRelease(list);
            ok
        }
    }

    /// The enabled Latin and Cyrillic layouts. Input methods that are not keyboard layouts
    /// (Character Palette, Press and Hold) are not in the list at all.
    pub fn enabled_pair() -> Result<Pair, Unsupported> {
        let list = sources(false);
        if list.is_empty() {
            return Err(Unsupported::Unreadable);
        }
        let layouts = list
            .into_iter()
            .map(|(id, data)| {
                let layout = Layout::new(id.clone(), data);
                (id, layout.script, layout)
            })
            .collect();
        let ((_, latin), (_, cyrillic)) = choose(layouts)?;
        Ok(Pair::new(latin, cyrillic))
    }

    /// Keyboard layouts as (id, `uchr` data): the enabled ones, or every installed one.
    fn sources(all_installed: bool) -> Vec<(String, Vec<u8>)> {
        let mut out = Vec::new();
        unsafe {
            let list = TISCreateInputSourceList(std::ptr::null(), all_installed as u8);
            if list.is_null() {
                return out;
            }
            for i in 0..CFArrayGetCount(list) {
                let source = CFArrayGetValueAtIndex(list, i);
                let kind = TISGetInputSourceProperty(source, kTISPropertyInputSourceType);
                if kind.is_null() || CFEqual(kind, kTISTypeKeyboardLayout) == 0 {
                    continue;
                }
                let data = TISGetInputSourceProperty(source, kTISPropertyUnicodeKeyLayoutData);
                let id = TISGetInputSourceProperty(source, kTISPropertyInputSourceID);
                if data.is_null() || id.is_null() {
                    continue;
                }
                let bytes = std::slice::from_raw_parts(CFDataGetBytePtr(data), CFDataGetLength(data) as usize).to_vec();
                out.push((cf_string(id), bytes));
            }
            CFRelease(list);
        }
        out
    }

    unsafe fn cf_string(s: CFTypeRef) -> String {
        let mut buf = [0u8; 256];
        if CFStringGetCString(s, buf.as_mut_ptr(), buf.len() as isize, UTF8) == 0 {
            return String::new();
        }
        let end = buf.iter().position(|&b| b == 0).unwrap_or(buf.len());
        String::from_utf8_lossy(&buf[..end]).into_owned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scripts_are_judged_by_majority() {
        assert_eq!(script_of("abcdefghijklmnopqrstuvwxyz"), Script::Latin);
        assert_eq!(script_of("фисвуапршолдьтщзйкыегмцчня"), Script::Cyrillic);
        assert_eq!(script_of("αβγδε"), Script::Other);
        assert_eq!(script_of(""), Script::Other);
    }

    fn l(id: &str, s: Script) -> (String, Script, ()) {
        (id.into(), s, ())
    }

    #[test]
    fn one_of_each_is_a_pair() {
        let got = choose(vec![l("US", Script::Latin), l("Russian", Script::Cyrillic)]).unwrap();
        assert_eq!((got.0 .0.as_str(), got.1 .0.as_str()), ("US", "Russian"));
    }

    #[test]
    fn other_scripts_are_ignored() {
        assert!(choose(vec![l("US", Script::Latin), l("Greek", Script::Other), l("Russian", Script::Cyrillic)]).is_ok());
    }

    #[test]
    fn a_missing_or_doubled_script_says_which() {
        assert_eq!(choose(vec![l("Russian", Script::Cyrillic)]).unwrap_err(), Unsupported::NoLatin);
        assert_eq!(choose(vec![l("US", Script::Latin)]).unwrap_err(), Unsupported::NoCyrillic);
        assert!(matches!(
            choose(vec![l("US", Script::Latin), l("ABC", Script::Latin), l("Russian", Script::Cyrillic)]),
            Err(Unsupported::SeveralLatin(_))
        ));
        assert!(matches!(
            choose(vec![l("US", Script::Latin), l("Russian", Script::Cyrillic), l("Russian-PC", Script::Cyrillic)]),
            Err(Unsupported::SeveralCyrillic(_))
        ));
    }

    // The real layouts are checked in tests/layouts.rs: TIS aborts the process when it is
    // called off the main thread, and libtest runs tests on worker threads.
}
