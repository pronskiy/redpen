//! What was typed since the last word boundary, and the modifier taps that ask for a
//! convert (G2.1).
//!
//! Pure, like `doublecopy.rs`: the tap (G2.2) feeds it events with their timestamps and the
//! active layout, and acts on what comes back. No keyboard, no clock, no AppKit, so every
//! reset rule and gesture is unit-tested without pressing anything.
//!
//! It stores keys, never characters: a fix replays the same keys in the other layout, and
//! the text of a word in either layout comes from `layout.rs` when it is needed.

use super::layout::{Key, Script};
use std::time::{Duration, Instant};

/// Which keys make letters, in either layout of the pair. On the Mac Russian layout the keys
/// that are punctuation in U.S. (`[ ] ; ' , .` and more) are letters, so they are part of
/// a word, not its end.
pub trait Letters {
    fn is_letter(&self, key: Key) -> bool;
}

// CGEventFlags bits, the same values NSEvent uses.
pub const CAPS: u64 = 1 << 16;
pub const SHIFT: u64 = 1 << 17;
pub const CONTROL: u64 = 1 << 18;
pub const OPTION: u64 = 1 << 19;
pub const COMMAND: u64 = 1 << 20;

// The device-dependent bits in the same flags, which tell left and right apart (IOKit's
// NX_DEVICE*KEYMASK).
const DEVICE_LEFT_CONTROL: u64 = 0x0001;
const DEVICE_LEFT_SHIFT: u64 = 0x0002;
const DEVICE_RIGHT_SHIFT: u64 = 0x0004;
const DEVICE_LEFT_COMMAND: u64 = 0x0008;
const DEVICE_RIGHT_COMMAND: u64 = 0x0010;
const DEVICE_LEFT_OPTION: u64 = 0x0020;
const DEVICE_RIGHT_OPTION: u64 = 0x0040;
const DEVICE_RIGHT_CONTROL: u64 = 0x2000;

// Keycodes (`kVK_*`).
pub const SPACE: u16 = 49;
pub const BACKSPACE: u16 = 51;
const RETURN: u16 = 36;
const KEYPAD_ENTER: u16 = 76;
const TAB: u16 = 48;
const LEFT_SHIFT: u16 = 56;
const RIGHT_SHIFT: u16 = 60;
const LEFT_OPTION: u16 = 58;
const RIGHT_OPTION: u16 = 61;
const LEFT_COMMAND: u16 = 55;
const RIGHT_COMMAND: u16 = 54;
const LEFT_CONTROL: u16 = 59;
const RIGHT_CONTROL: u16 = 62;

/// Keys that move the caret or leave the text: whatever was being typed is no longer next
/// to the caret, so nothing before them can be fixed. Esc, forward delete, Help, the arrows,
/// Home/End/Page keys and the F-keys.
const MOVES: [u16; 30] = [
    53, 117, 114, 123, 124, 125, 126, 115, 119, 116, 121, //
    122, 120, 99, 118, 96, 97, 98, 100, 101, 109, 103, 111, 105, 107, 113, 106, 64, 79, 80,
];

const QUOTE: u16 = 39;
const MINUS: u16 = 27;
const EQUAL: u16 = 24;
const PERIOD: u16 = 47;
const COMMA: u16 = 43;
const SEMICOLON: u16 = 41;

const fn k(code: u16, shift: bool) -> Key {
    Key { code, shift, caps: false }
}

/// Two keys that, typed one right after the other on the Cyrillic layout, are always symbols
/// meant on the Latin one: `ЭЭ` is `""`, `-Ю` is `->`, `=Ю` is `=>`, `Б-` is `<-`. Fixed at
/// the second key, without waiting for a boundary; the layout stays (Roman, 2026-12-22).
pub const SYMBOLS: [[Key; 2]; 4] = [
    [k(QUOTE, true), k(QUOTE, true)],
    [k(MINUS, false), k(PERIOD, true)],
    [k(EQUAL, false), k(PERIOD, true)],
    [k(COMMA, true), k(MINUS, false)],
];

/// Keys that, typed between two digits on the Cyrillic layout, are the separator meant on the
/// Latin one: `10Ж30` is `10:30`, `3ю5` is `3.5`, `3б5` is `3,5`. Fixed at the digit after,
/// since "10Ж" alone can be a class or a flat; the layout stays (Roman, 2026-12-28).
pub const SEPARATORS: [Key; 3] = [k(SEMICOLON, true), k(PERIOD, false), k(COMMA, false)];

/// 0–9 on the top row, then on the keypad.
pub const DIGITS: [u16; 20] = [29, 18, 19, 20, 21, 23, 22, 26, 28, 25, 82, 83, 84, 85, 86, 87, 88, 89, 91, 92];

fn is_digit(key: Key) -> bool {
    !key.shift && !key.caps && DIGITS.contains(&key.code)
}

/// A word longer than this is a token (a hash, a URL without slashes), not something
/// mistyped in the wrong layout.
pub const MAX_WORD: usize = 32;

/// A modifier tap is a press and release with nothing else between, this quick.
pub const TAP: Duration = Duration::from_millis(300);
/// The second tap of a double has to finish this soon after the first.
pub const DOUBLE: Duration = Duration::from_millis(400);
/// The convert key undoes an auto-fix this soon after it, if nothing was typed between.
pub const UNDO: Duration = Duration::from_secs(5);

/// The convert key, `switcher_key` in config.json.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gesture {
    DoubleShift,
    Option,
    RightOption,
    DoubleOption,
    RightCommand,
}

impl Gesture {
    pub fn parse(s: &str) -> Option<Self> {
        Some(match s {
            "double_shift" => Self::DoubleShift,
            "option" => Self::Option,
            "right_option" => Self::RightOption,
            "double_option" => Self::DoubleOption,
            "right_command" => Self::RightCommand,
            _ => return None,
        })
    }

    /// Whether a tap of this modifier key counts, and whether it takes two.
    fn wants(self, code: u16) -> Option<bool> {
        match (self, code) {
            (Self::DoubleShift, LEFT_SHIFT | RIGHT_SHIFT) => Some(true),
            (Self::Option, LEFT_OPTION | RIGHT_OPTION) => Some(false),
            (Self::RightOption, RIGHT_OPTION) => Some(false),
            (Self::DoubleOption, LEFT_OPTION | RIGHT_OPTION) => Some(true),
            (Self::RightCommand, RIGHT_COMMAND) => Some(false),
            _ => None,
        }
    }
}

/// The modifier a `flagsChanged` keycode belongs to, its side's device bit and the
/// side-blind bit of the others.
fn modifier(code: u16) -> Option<(u64, u64)> {
    Some(match code {
        LEFT_SHIFT => (DEVICE_LEFT_SHIFT, SHIFT),
        RIGHT_SHIFT => (DEVICE_RIGHT_SHIFT, SHIFT),
        LEFT_OPTION => (DEVICE_LEFT_OPTION, OPTION),
        RIGHT_OPTION => (DEVICE_RIGHT_OPTION, OPTION),
        LEFT_COMMAND => (DEVICE_LEFT_COMMAND, COMMAND),
        RIGHT_COMMAND => (DEVICE_RIGHT_COMMAND, COMMAND),
        LEFT_CONTROL => (DEVICE_LEFT_CONTROL, CONTROL),
        RIGHT_CONTROL => (DEVICE_RIGHT_CONTROL, CONTROL),
        _ => return None,
    })
}

/// Same modifier, either side: double Shift may be left then right.
fn kind(code: u16) -> u16 {
    match code {
        RIGHT_SHIFT => LEFT_SHIFT,
        RIGHT_OPTION => LEFT_OPTION,
        RIGHT_COMMAND => LEFT_COMMAND,
        RIGHT_CONTROL => LEFT_CONTROL,
        c => c,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    KeyDown { code: u16, flags: u64, layout: Script },
    /// A modifier key went down or up; `flags` are the flags after the change.
    FlagsChanged { code: u16, flags: u64 },
    MouseDown,
    /// Another app came to the front.
    AppSwitched,
}

/// How a word came to read the way it does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Origin {
    Typed,
    /// By an auto-fix.
    Fixed,
    /// By the convert key while it was being typed; what that teaches waits for its end.
    Converted,
    /// By the convert key, lesson given.
    Taught,
    /// Back as typed, by the convert key.
    Restored,
}

/// Keys a fix takes back and replays, in the order they were typed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Typed {
    /// The layout they were typed in.
    pub layout: Script,
    /// A one-letter word and the space after it, typed just before `word` in the same
    /// layout: "Z levf" → "Я думаю". Whether that letter is a word in the other language is
    /// the caller's to check.
    pub carry: Option<[Key; 2]>,
    pub word: Vec<Key>,
    /// The boundary key that ended the word, and any boundaries typed since.
    pub trailing: Vec<Key>,
    pub origin: Origin,
}

impl Typed {
    /// Everything, carry first: what to delete and what to replay.
    pub fn keys(&self) -> Vec<Key> {
        let mut out: Vec<Key> = self.carry.map(Vec::from).unwrap_or_default();
        out.extend(&self.word);
        out.extend(&self.trailing);
        out
    }
}

impl Origin {
    /// After the convert key: `to` for a word as typed, `Restored` for one already changed.
    fn converted(self, to: Origin) -> Origin {
        match self {
            Self::Typed | Self::Restored => to,
            Self::Fixed | Self::Converted | Self::Taught => Self::Restored,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Action {
    None,
    /// A word just ended at a boundary key; the boundary is the event being handled, last in
    /// `trailing`. The caller decides, and on a fix holds that event and calls `fixed`.
    Word(Typed),
    /// The convert key, with what it should convert.
    Convert(Target),
    /// One of `SYMBOLS`, or one of `SEPARATORS` and the digit after it, was just typed on the
    /// Cyrillic layout: `word` holds the two keys, the second being the event handled. The caller
    /// holds that event and calls `symbols_fixed`.
    Symbols(Typed),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Which {
    Current,
    Last,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Target {
    /// The word being typed; `trailing` is empty.
    Current(Typed),
    /// The last finished word with its boundary. `undo` when it is an auto-fix the user is
    /// taking back: revert it and remember the word as an exception.
    Last { typed: Typed, undo: bool },
    /// A symbol pair just fixed, being taken back: type its Cyrillic reading again.
    Symbols(Typed),
    /// Nothing typed to convert: the selection (G3.1).
    Selection,
}

/// A modifier that went down alone and may become a tap.
#[derive(Clone, Copy)]
struct Down {
    code: u16,
    at: Instant,
}

/// Decides which layout a key was typed in, from two witnesses: the record of the current
/// layout, and the character the key event carries.
///
/// The character wins. After a program switches the layout macOS sometimes reports the new one
/// while keys still arrive in the old, until the window or field changes; dropping those keys
/// made the switcher look dead (0.1.8). Trusting the character is safe even if it is the one
/// that is wrong: the word on screen is then already what a fix would type.
#[derive(Default)]
pub struct Placer {
    /// The layout keys arrive in while it differs from the record.
    off: Option<Script>,
}

impl Placer {
    /// `by_char`: the layout whose character this is, `Other` for neither, `None` when the
    /// key can't tell (a space, or "-", which both layouts type the same).
    pub fn place(&mut self, current: Script, by_char: Option<Script>) -> Script {
        if current == Script::Other {
            self.off = None;
            return Script::Other;
        }
        match by_char {
            Some(Script::Other) => Script::Other,
            Some(s) => {
                self.off = (s != current).then_some(s);
                s
            }
            None => self.off.unwrap_or(current),
        }
    }

    /// Whether the last letter came in another layout than the record says.
    pub fn off(&self) -> bool {
        self.off.is_some()
    }
}

pub struct Keys {
    gesture: Gesture,
    /// The word being typed.
    word: Vec<Key>,
    layout: Script,
    origin: Origin,
    carry: Option<[Key; 2]>,
    /// Letters on screen of a word that can't be fixed (too long, typed in two layouts, or
    /// in an unknown one): ignore it until the next boundary, or until it is deleted.
    skip: usize,
    /// The last finished word, kept until the next word starts, for the convert key.
    last: Option<Typed>,
    /// When the last word was auto-fixed, until any other key.
    fixed_at: Option<Instant>,
    down: Option<Down>,
    /// The first tap of a possible double: its modifier kind and when it ended.
    tapped: Option<(u16, Instant)>,
    /// The key typed just before, and its layout: the first half of a symbol pair.
    prev: Option<(Key, Script)>,
    /// The key before that: the digit in front of a separator.
    before: Option<Key>,
    /// The symbol pair just fixed, for the convert key's undo; `fixed_at` is its time.
    symbols: Option<Typed>,
}

impl Keys {
    pub fn new(gesture: Gesture) -> Self {
        Self {
            gesture,
            word: Vec::new(),
            layout: Script::Other,
            origin: Origin::Typed,
            carry: None,
            skip: 0,
            last: None,
            fixed_at: None,
            down: None,
            tapped: None,
            prev: None,
            before: None,
            symbols: None,
        }
    }

    pub fn gesture(&self) -> Gesture {
        self.gesture
    }

    pub fn set_gesture(&mut self, gesture: Gesture) {
        self.gesture = gesture;
        self.down = None;
        self.tapped = None;
    }

    /// Forget everything typed: the caret may be anywhere now.
    pub fn reset(&mut self) {
        self.clear_word();
        self.last = None;
        self.fixed_at = None;
        self.prev = None;
        self.before = None;
        self.symbols = None;
    }

    fn clear_word(&mut self) {
        self.word.clear();
        self.carry = None;
        self.skip = 0;
    }

    pub fn handle(&mut self, event: Event, at: Instant, letters: &impl Letters) -> Action {
        match event {
            Event::FlagsChanged { code, flags } => self.flags_changed(code, flags, at),
            Event::KeyDown { code, flags, layout } => {
                self.down = None;
                self.tapped = None;
                self.key_down(code, flags, layout, letters)
            }
            Event::MouseDown | Event::AppSwitched => {
                self.down = None;
                self.tapped = None;
                self.reset();
                Action::None
            }
        }
    }

    fn key_down(&mut self, code: u16, flags: u64, layout: Script, letters: &impl Letters) -> Action {
        // Any key ends the undo window, even one that changes nothing here.
        self.fixed_at = None;
        self.symbols = None;
        if flags & (COMMAND | CONTROL | OPTION) != 0 || MOVES.contains(&code) || layout == Script::Other {
            // A shortcut (bug 1), an Option character, the caret moving, or a layout the
            // switcher doesn't work with.
            let before = self.word.len().max(self.skip);
            self.reset();
            // A letter we couldn't place: what follows is the rest of its word, never a word
            // of its own. Only a letter that was typed: a shortcut leaves nothing on screen,
            // and counting it dropped the word after every ⌘V on the Russian layout (0.1.7).
            let typed = flags & (COMMAND | CONTROL | OPTION) == 0 && !MOVES.contains(&code);
            if typed && letters.is_letter(Key { code, shift: flags & SHIFT != 0, caps: flags & CAPS != 0 }) {
                self.skip = before + 1;
            }
            return Action::None;
        }
        if code == BACKSPACE {
            self.prev = None;
            self.before = None;
            self.backspace();
            return Action::None;
        }
        let key = Key { code, shift: flags & SHIFT != 0, caps: flags & CAPS != 0 };
        let (before, prev) = (self.before.take(), self.prev.replace((key, layout)));
        self.before = prev.map(|(key, _)| key);
        if let Some((first, Script::Cyrillic)) = prev {
            let separator = SEPARATORS.contains(&first) && is_digit(key) && before.is_some_and(is_digit);
            if layout == Script::Cyrillic && (separator || SYMBOLS.contains(&[first, key])) {
                // Not a word any more, whatever came before it.
                self.reset();
                if separator {
                    // The digit can start the next one: "10Ж30Ж15".
                    self.prev = Some((key, layout));
                }
                return Action::Symbols(Typed { layout, carry: None, word: vec![first, key], trailing: Vec::new(), origin: Origin::Typed });
            }
        }
        if letters.is_letter(key) {
            self.letter(key, layout);
            return Action::None;
        }
        self.boundary(key, code)
    }

    fn letter(&mut self, key: Key, layout: Script) {
        if !self.word.is_empty() && layout != self.layout {
            // The layout changed mid-word: neither half is a word, so neither may be checked
            // as one.
            let before = self.word.len();
            self.clear_word();
            self.skip = before;
        }
        if self.word.is_empty() && self.skip == 0 {
            self.carry = self.last.take().and_then(|last| {
                let one_letter = last.word.len() == 1 && last.carry.is_none();
                let one_space = last.trailing.len() == 1 && last.trailing[0] == Key::plain(SPACE);
                (one_letter && one_space && last.layout == layout).then(|| [last.word[0], last.trailing[0]])
            });
            self.layout = layout;
            self.origin = Origin::Typed;
        }
        self.last = None;
        if self.skip > 0 {
            self.skip += 1;
            return;
        }
        self.word.push(key);
        if self.word.len() > MAX_WORD {
            let before = self.word.len();
            self.clear_word();
            self.skip = before;
        }
    }

    fn boundary(&mut self, key: Key, code: u16) -> Action {
        let leaves_line = matches!(code, RETURN | KEYPAD_ENTER | TAB);
        if self.skip > 0 {
            self.clear_word();
            return Action::None;
        }
        if self.word.is_empty() {
            // Another boundary after a word: "ghbdtn! " still converts as a whole.
            match &mut self.last {
                Some(last) if !leaves_line && last.trailing.len() < 4 => last.trailing.push(key),
                _ => self.last = None,
            }
            return Action::None;
        }
        let typed = Typed {
            layout: self.layout,
            carry: self.carry.take(),
            word: std::mem::take(&mut self.word),
            trailing: vec![key],
            origin: self.origin,
        };
        // Return, Enter and Tab can send a message or leave the field: the word is reported
        // for a fix before they go through, but not kept for the convert key after.
        self.last = (!leaves_line).then(|| {
            let origin = if typed.origin == Origin::Converted { Origin::Taught } else { typed.origin };
            Typed { origin, ..typed.clone() }
        });
        Action::Word(typed)
    }

    fn backspace(&mut self) {
        if self.skip > 0 {
            self.skip -= 1;
            return;
        }
        if self.word.pop().is_some() {
            if self.word.is_empty() {
                self.carry = None;
            }
            return;
        }
        // Deleting back into the last word makes it the word being typed again.
        let Some(last) = &mut self.last else { return };
        last.trailing.pop();
        if last.trailing.is_empty() {
            let last = self.last.take().expect("checked above");
            self.word = last.word;
            self.layout = last.layout;
            self.origin = last.origin;
            self.carry = last.carry;
        }
    }

    fn flags_changed(&mut self, code: u16, flags: u64, at: Instant) -> Action {
        let Some((device, own)) = modifier(code) else {
            // Caps Lock or Fn: not a gesture, and it spoils one in progress.
            self.down = None;
            self.tapped = None;
            return Action::None;
        };
        let pressed = flags & device != 0;
        if pressed {
            // Alone: no other modifier held.
            let others = flags & (SHIFT | CONTROL | OPTION | COMMAND) & !own;
            self.down = (others == 0).then_some(Down { code, at });
            return Action::None;
        }
        let tap = matches!(self.down.take(), Some(d) if d.code == code && at.saturating_duration_since(d.at) <= TAP);
        if !tap {
            self.tapped = None;
            return Action::None;
        }
        match self.gesture.wants(code) {
            None => {
                self.tapped = None;
                Action::None
            }
            Some(false) => self.convert(at),
            Some(true) => match self.tapped.take() {
                Some((k, t)) if k == kind(code) && at.saturating_duration_since(t) <= DOUBLE => self.convert(at),
                _ => {
                    self.tapped = Some((kind(code), at));
                    Action::None
                }
            },
        }
    }

    fn convert(&mut self, at: Instant) -> Action {
        self.tapped = None;
        if let Some(pair) = self.symbols.take() {
            if matches!(self.fixed_at, Some(t) if at.saturating_duration_since(t) <= UNDO) {
                return Action::Convert(Target::Symbols(pair));
            }
        }
        if !self.word.is_empty() {
            return Action::Convert(Target::Current(Typed {
                layout: self.layout,
                carry: self.carry,
                word: self.word.clone(),
                trailing: Vec::new(),
                origin: self.origin,
            }));
        }
        if let Some(last) = &self.last {
            let undo = matches!(self.fixed_at, Some(t) if at.saturating_duration_since(t) <= UNDO);
            return Action::Convert(Target::Last { typed: last.clone(), undo });
        }
        Action::Convert(Target::Selection)
    }

    /// The caller fixed the word `Action::Word` just reported: it now reads in the other
    /// layout, and the convert key can take the fix back for a while. `with_carry` says
    /// whether the letter before went along; if not, it is no longer part of the word.
    pub fn fixed(&mut self, at: Instant, with_carry: bool) {
        if let Some(last) = &mut self.last {
            last.layout = last.layout.other();
            last.origin = Origin::Fixed;
            if !with_carry {
                last.carry = None;
            }
        }
        self.fixed_at = Some(at);
    }

    /// The caller replaced the symbol pair `Action::Symbols` reported; the convert key can
    /// take it back for a while.
    pub fn symbols_fixed(&mut self, at: Instant, pair: Typed) {
        self.symbols = Some(pair);
        self.fixed_at = Some(at);
    }

    /// The caller converted what `Target` named: it reads in the other layout now, and typing
    /// on continues it there.
    pub fn converted(&mut self, which: Which) {
        self.fixed_at = None;
        match which {
            Which::Current => {
                self.layout = self.layout.other();
                self.origin = self.origin.converted(Origin::Converted);
            }
            Which::Last => {
                if let Some(last) = &mut self.last {
                    last.layout = last.layout.other();
                    last.origin = last.origin.converted(Origin::Taught);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// U.S. letter keys plus the keys that are letters on the Mac Russian layout.
    struct Fake;
    impl Letters for Fake {
        fn is_letter(&self, key: Key) -> bool {
            const LETTER_KEYS: [u16; 26] =
                [0, 11, 8, 2, 14, 3, 5, 4, 34, 38, 40, 37, 46, 45, 31, 35, 12, 15, 1, 17, 32, 9, 13, 7, 16, 6];
            LETTER_KEYS.contains(&key.code) || [33, 30, 41, 39, 43, 47, 50].contains(&key.code)
        }
    }

    const LAT: Script = Script::Latin;
    const CYR: Script = Script::Cyrillic;
    /// Shift+1: "!" in U.S., "!" in Russian. The comma key is no boundary: it is "б".
    const BANG: Key = Key { code: 18, shift: true, caps: false };

    /// The keycode of a U.S. letter.
    fn code(c: char) -> u16 {
        let i = "abcdefghijklmnopqrstuvwxyz".find(c).unwrap();
        [0, 11, 8, 2, 14, 3, 5, 4, 34, 38, 40, 37, 46, 45, 31, 35, 12, 15, 1, 17, 32, 9, 13, 7, 16, 6][i]
    }

    fn keys_of(s: &str) -> Vec<Key> {
        s.chars().map(|c| Key { code: code(c.to_ascii_lowercase()), shift: c.is_uppercase(), caps: false }).collect()
    }

    struct Run {
        keys: Keys,
        t: Instant,
    }

    impl Run {
        fn new() -> Self {
            Self::with(Gesture::DoubleShift)
        }
        fn with(g: Gesture) -> Self {
            Self { keys: Keys::new(g), t: Instant::now() }
        }
        fn wait(&mut self, ms: u64) {
            self.t += Duration::from_millis(ms);
        }
        fn send(&mut self, e: Event) -> Action {
            self.wait(30);
            self.keys.handle(e, self.t, &Fake)
        }
        fn key(&mut self, code: u16, flags: u64, layout: Script) -> Action {
            self.send(Event::KeyDown { code, flags, layout })
        }
        /// Types letters in a layout; capitals with Shift. Returns the last action.
        fn type_in(&mut self, s: &str, layout: Script) -> Action {
            let mut last = Action::None;
            for c in s.chars() {
                last = match c {
                    ' ' => self.key(SPACE, 0, layout),
                    '!' => self.key(BANG.code, SHIFT, layout),
                    '\n' => self.key(RETURN, 0, layout),
                    '⌫' => self.key(BACKSPACE, 0, layout),
                    _ => self.key(code(c.to_ascii_lowercase()), if c.is_uppercase() { SHIFT } else { 0 }, layout),
                };
            }
            last
        }
        fn tap(&mut self, code: u16) -> Action {
            let (device, own) = modifier(code).unwrap();
            self.send(Event::FlagsChanged { code, flags: own | device });
            self.send(Event::FlagsChanged { code, flags: 0 })
        }
        fn double_shift(&mut self) -> Action {
            self.tap(LEFT_SHIFT);
            self.tap(LEFT_SHIFT)
        }
    }

    fn word(a: Action) -> Typed {
        match a {
            Action::Word(t) => t,
            other => panic!("expected a word, got {other:?}"),
        }
    }

    #[test]
    fn a_word_ends_at_a_space() {
        let mut r = Run::new();
        let t = word(r.type_in("ghbdtn ", LAT));
        assert_eq!(t.word, keys_of("ghbdtn"));
        assert_eq!(t.trailing, vec![Key::plain(SPACE)]);
        assert_eq!(t.layout, LAT);
        assert_eq!(t.carry, None);
    }

    #[test]
    fn keys_that_are_letters_in_russian_stay_in_the_word() {
        // "[jhjij" is "хорошо": the bracket is a letter there.
        let mut r = Run::new();
        assert_eq!(r.key(33, 0, LAT), Action::None);
        let t = word(r.type_in("jhjij ", LAT));
        assert_eq!(t.word.len(), 6);
    }

    #[test]
    fn capitals_are_kept_with_the_key() {
        let mut r = Run::new();
        let t = word(r.type_in("Ghbdtn ", LAT));
        assert!(t.word[0].shift);
    }

    #[test]
    fn a_shortcut_clears_the_word_bug_1() {
        let mut r = Run::new();
        r.type_in("gh", LAT);
        r.key(code('k'), COMMAND, LAT);
        let t = word(r.type_in("bdtn ", LAT));
        assert_eq!(t.word, keys_of("bdtn"), "no fix may span the shortcut");
        r.type_in("ab", LAT);
        r.key(code('a'), CONTROL, LAT);
        assert_eq!(r.type_in(" ", LAT), Action::None);
    }

    #[test]
    fn option_characters_clear_the_word() {
        let mut r = Run::new();
        r.type_in("gh", LAT);
        r.key(code('e'), OPTION, LAT);
        assert_eq!(word(r.type_in("x ", LAT)).word, keys_of("x"));
    }

    #[test]
    fn moving_the_caret_or_clicking_forgets_everything() {
        for e in [
            Event::KeyDown { code: 123, flags: 0, layout: LAT },
            Event::KeyDown { code: 53, flags: 0, layout: LAT },
            Event::MouseDown,
            Event::AppSwitched,
        ] {
            let mut r = Run::new();
            r.type_in("ghbdtn ", LAT);
            r.type_in("ab", LAT);
            r.send(e);
            assert_eq!(r.type_in(" ", LAT), Action::None, "{e:?}");
            assert_eq!(r.double_shift(), Action::Convert(Target::Selection), "{e:?}");
        }
    }

    #[test]
    fn a_layout_change_mid_word_drops_the_word() {
        let mut r = Run::new();
        r.type_in("gh", LAT);
        assert_eq!(r.type_in("bd ", CYR), Action::None, "half a word is not a word");
        assert_eq!(word(r.type_in("ghbdtn ", CYR)).word, keys_of("ghbdtn"));
    }

    #[test]
    fn deleting_a_dropped_word_starts_a_fresh_one() {
        // Typed two letters, noticed, switched the layout, typed one more, deleted all three.
        let mut r = Run::new();
        r.type_in("gh", LAT);
        r.type_in("b⌫⌫⌫", CYR);
        assert_eq!(word(r.type_in("ghbdtn ", CYR)).word, keys_of("ghbdtn"));
        // One letter left on screen: still the dropped word.
        r.type_in("gh", LAT);
        r.type_in("b⌫⌫", CYR);
        assert_eq!(r.type_in("ghbdtn ", CYR), Action::None);
    }

    #[test]
    fn a_shortcut_does_not_drop_the_next_word() {
        // ⌘V on the Russian layout carries a Latin "v", so its layout can come in as Other.
        for layout in [CYR, Script::Other] {
            let mut r = Run::new();
            r.key(code('v'), COMMAND, layout);
            assert_eq!(word(r.type_in("ghbdtn ", CYR)).word, keys_of("ghbdtn"), "{layout:?}");
        }
    }

    const NOTHING: Option<Script> = None;

    #[test]
    fn the_character_outweighs_the_record() {
        // macOS says Cyrillic, the keys still come in Latin (its layout switch got stuck).
        let mut p = Placer::default();
        assert_eq!(p.place(CYR, Some(LAT)), LAT);
        assert_eq!(p.place(CYR, NOTHING), LAT, "a hyphen or a space goes with the letters around it");
        assert!(p.off());
        assert_eq!(p.place(CYR, Some(CYR)), CYR);
        assert_eq!(p.place(CYR, NOTHING), CYR);
        assert!(!p.off());
    }

    #[test]
    fn a_strange_character_or_layout_is_not_placed() {
        let mut p = Placer::default();
        assert_eq!(p.place(LAT, Some(Script::Other)), Script::Other);
        assert_eq!(p.place(LAT, Some(LAT)), LAT);
        // An input method typing Latin letters is not the U.S. layout.
        assert_eq!(p.place(Script::Other, Some(LAT)), Script::Other);
    }

    #[test]
    fn a_layout_outside_the_pair_is_not_tracked() {
        let mut r = Run::new();
        r.type_in("gh", Script::Other);
        assert_eq!(r.type_in(" ", Script::Other), Action::None);
    }

    fn press(r: &mut Run, key: Key, layout: Script) -> Action {
        r.key(key.code, if key.shift { SHIFT } else { 0 }, layout)
    }

    #[test]
    fn a_symbol_pair_fires_at_its_second_key_on_cyrillic() {
        for pair in SYMBOLS {
            let mut r = Run::new();
            r.type_in("a ", CYR);
            assert!(!matches!(press(&mut r, pair[0], CYR), Action::Symbols(_)));
            match press(&mut r, pair[1], CYR) {
                Action::Symbols(t) => assert_eq!((t.word, t.layout), (pair.to_vec(), CYR)),
                other => panic!("{pair:?}: {other:?}"),
            }
            // Over: the next word starts clean, and a third key pairs with nothing.
            assert!(!matches!(press(&mut r, pair[1], CYR), Action::Symbols(_)));
            assert_eq!(word(r.type_in(" ghbdtn ", CYR)).word, keys_of("ghbdtn"));
        }
    }

    #[test]
    fn a_symbol_pair_needs_cyrillic_and_nothing_between() {
        let [first, second] = SYMBOLS[1];
        let mut r = Run::new();
        press(&mut r, first, LAT);
        assert!(!matches!(press(&mut r, second, LAT), Action::Symbols(_)), "typed as meant");
        press(&mut r, first, LAT);
        assert!(!matches!(press(&mut r, second, CYR), Action::Symbols(_)), "the halves in two layouts");
        press(&mut r, first, CYR);
        r.type_in("⌫", CYR);
        assert!(!matches!(press(&mut r, second, CYR), Action::Symbols(_)), "a backspace between");
        press(&mut r, first, CYR);
        r.key(code('a'), COMMAND, CYR);
        assert!(!matches!(press(&mut r, second, CYR), Action::Symbols(_)), "a shortcut between");
    }

    /// Digits and separators by what they mean on U.S. Returns the last action.
    fn number(r: &mut Run, s: &str, layout: Script) -> Action {
        let mut last = Action::None;
        for c in s.chars() {
            let key = match c {
                ':' => SEPARATORS[0],
                '.' => SEPARATORS[1],
                ',' => SEPARATORS[2],
                d => Key::plain(DIGITS[d.to_digit(10).unwrap() as usize]),
            };
            last = press(r, key, layout);
        }
        last
    }

    #[test]
    fn a_separator_between_digits_fires_at_the_digit_after() {
        for (typed, sep) in [("10:3", 0), ("3.5", 1), ("3,5", 2)] {
            let mut r = Run::new();
            let (head, tail) = typed.split_at(typed.len() - 1);
            assert_eq!(number(&mut r, head, CYR), Action::None, "{typed}: not before the digit");
            let digit = Key::plain(DIGITS[tail.parse::<usize>().unwrap()]);
            match number(&mut r, tail, CYR) {
                Action::Symbols(t) => assert_eq!((t.word, t.layout), (vec![SEPARATORS[sep], digit], CYR)),
                other => panic!("{typed}: {other:?}"),
            }
            // The rest of the number is left alone, and so is the word after it.
            assert_eq!(number(&mut r, "0", CYR), Action::None);
            assert_eq!(word(r.type_in(" ghbdtn ", CYR)).word, keys_of("ghbdtn"));
        }
    }

    #[test]
    fn every_separator_in_a_number_is_fixed() {
        // "1:2:3" and an address: the digit that fixed one separator starts the next.
        let mut r = Run::new();
        assert!(matches!(number(&mut r, "1:2", CYR), Action::Symbols(_)));
        assert!(matches!(number(&mut r, ":3", CYR), Action::Symbols(_)));
        assert!(matches!(number(&mut r, ".4", CYR), Action::Symbols(_)));
    }

    #[test]
    fn a_separator_needs_a_digit_on_both_sides_and_cyrillic() {
        let fired = |a: Action| matches!(a, Action::Symbols(_));
        let mut r = Run::new();
        assert!(!fired(number(&mut r, "10:30", LAT)), "typed as meant");
        let mut r = Run::new();
        assert!(!fired(number(&mut r, ":3", CYR)), "nothing before");
        let mut r = Run::new();
        r.type_in("a", CYR);
        assert!(!fired(number(&mut r, ":3", CYR)), "a letter before");
        let mut r = Run::new();
        number(&mut r, "1:", CYR);
        r.type_in(" ", CYR);
        assert!(!fired(number(&mut r, "3", CYR)), "a space after: \"1Ж 3\"");
        let mut r = Run::new();
        number(&mut r, "1", CYR);
        r.send(Event::MouseDown);
        assert!(!fired(number(&mut r, ":3", CYR)), "a click between");
        let mut r = Run::new();
        number(&mut r, "1", CYR);
        press(&mut r, Key { shift: false, ..SEPARATORS[0] }, CYR);
        assert!(!fired(number(&mut r, "3", CYR)), "a lowercase ж is \";\"");
    }

    fn last_origin(r: &mut Run) -> Origin {
        match r.double_shift() {
            Action::Convert(Target::Last { typed, .. }) => typed.origin,
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn a_word_remembers_how_it_came_to_read_so() {
        let mut r = Run::new();
        assert_eq!(word(r.type_in("gh ", LAT)).origin, Origin::Typed);
        r.keys.fixed(r.t, false);
        assert_eq!(last_origin(&mut r), Origin::Fixed);
        r.keys.converted(Which::Last);
        assert_eq!(last_origin(&mut r), Origin::Restored);
        r.keys.converted(Which::Last);
        assert_eq!(last_origin(&mut r), Origin::Taught);

        // Converted half-way: said at the end of the word, and only once.
        let mut r = Run::new();
        r.type_in("gh", LAT);
        assert!(matches!(r.double_shift(), Action::Convert(Target::Current(_))));
        r.keys.converted(Which::Current);
        assert_eq!(word(r.type_in("b ", CYR)).origin, Origin::Converted);
        assert_eq!(word(r.type_in("⌫ ", CYR)).origin, Origin::Taught, "reopened and ended again");
        assert_eq!(word(r.type_in("gh ", CYR)).origin, Origin::Typed, "the next word is new");
    }

    #[test]
    fn the_convert_key_takes_a_separator_back() {
        let mut r = Run::new();
        let Action::Symbols(t) = number(&mut r, "10:3", CYR) else { panic!() };
        r.keys.symbols_fixed(r.t, t.clone());
        assert_eq!(r.double_shift(), Action::Convert(Target::Symbols(t)));
        assert_eq!(number(&mut r, "0", CYR), Action::None, "and it stays back");
    }

    #[test]
    fn the_convert_key_takes_a_symbol_pair_back() {
        let [first, second] = SYMBOLS[0];
        let mut r = Run::new();
        press(&mut r, first, CYR);
        let Action::Symbols(t) = press(&mut r, second, CYR) else { panic!() };
        r.keys.symbols_fixed(r.t, t.clone());
        assert_eq!(r.double_shift(), Action::Convert(Target::Symbols(t.clone())));
        assert_eq!(r.double_shift(), Action::Convert(Target::Selection), "only once");

        press(&mut r, first, CYR);
        press(&mut r, second, CYR);
        r.keys.symbols_fixed(r.t, t);
        r.type_in(" ", CYR);
        assert_eq!(r.double_shift(), Action::Convert(Target::Selection), "a key between ends it");
    }

    #[test]
    fn an_untracked_letter_drops_the_rest_of_its_word() {
        // The layout record catches up after the first letter of "ghbdtn": "hbdtn" alone is
        // not what was typed, so it must not be checked. The next word is.
        let mut r = Run::new();
        r.type_in("g", Script::Other);
        assert_eq!(r.type_in("hbdtn ", LAT), Action::None);
        assert_eq!(word(r.type_in("ghbdtn ", LAT)).word, keys_of("ghbdtn"));
    }

    #[test]
    fn backspace_takes_back_a_key() {
        let mut r = Run::new();
        let t = word(r.type_in("ghbx⌫dtn ", LAT));
        assert_eq!(t.word, keys_of("ghbdtn"));
    }

    #[test]
    fn backspace_after_the_space_reopens_the_word() {
        let mut r = Run::new();
        r.type_in("ghbd ⌫", LAT);
        let t = word(r.type_in("tn ", LAT));
        assert_eq!(t.word, keys_of("ghbdtn"));
    }

    #[test]
    fn too_long_is_a_token_not_a_word() {
        let mut r = Run::new();
        assert_eq!(r.type_in(&"ab".repeat(20), LAT), Action::None);
        assert_eq!(r.type_in(" ", LAT), Action::None);
        assert!(matches!(r.type_in("ok ", LAT), Action::Word(_)), "the next word is tracked again");
    }

    #[test]
    fn a_one_letter_word_before_is_carried() {
        // "Z levf" is "Я думаю".
        let mut r = Run::new();
        assert!(matches!(r.type_in("Z ", LAT), Action::Word(_)));
        let t = word(r.type_in("levf ", LAT));
        let z = Key { code: code('z'), shift: true, caps: false };
        assert_eq!(t.carry, Some([z, Key::plain(SPACE)]));
        assert_eq!(t.keys().len(), 2 + 4 + 1);
    }

    #[test]
    fn nothing_is_carried_across_two_spaces_a_comma_or_a_layout() {
        for (first, layout) in [("z  ", LAT), ("z! ", LAT), ("z ", CYR)] {
            let mut r = Run::new();
            r.type_in(first, layout);
            assert_eq!(word(r.type_in("levf ", LAT)).carry, None, "{first:?} {layout:?}");
        }
        let mut r = Run::new();
        r.type_in("zz ", LAT);
        assert_eq!(word(r.type_in("levf ", LAT)).carry, None, "two letters is a word of its own");
    }

    #[test]
    fn double_shift_converts_the_word_being_typed() {
        let mut r = Run::new();
        r.type_in("ghbd", LAT);
        match r.double_shift() {
            Action::Convert(Target::Current(t)) => {
                assert_eq!(t.word, keys_of("ghbd"));
                assert!(t.trailing.is_empty());
            }
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn after_the_space_it_converts_the_last_word_with_its_boundaries() {
        let mut r = Run::new();
        r.type_in("ghbdtn! ", LAT);
        match r.double_shift() {
            Action::Convert(Target::Last { typed, undo }) => {
                assert_eq!(typed.word, keys_of("ghbdtn"));
                assert_eq!(typed.trailing, vec![BANG, Key::plain(SPACE)]);
                assert!(!undo);
            }
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn return_reports_the_word_but_keeps_nothing() {
        let mut r = Run::new();
        assert!(matches!(r.type_in("ghbdtn\n", LAT), Action::Word(_)));
        assert_eq!(r.double_shift(), Action::Convert(Target::Selection));
    }

    #[test]
    fn a_new_word_drops_the_last_one() {
        let mut r = Run::new();
        r.type_in("ghbdtn ", LAT);
        r.type_in("rf", LAT);
        assert!(matches!(r.double_shift(), Action::Convert(Target::Current(t)) if t.word == keys_of("rf")));
    }

    #[test]
    fn shift_for_a_capital_is_not_a_tap() {
        let mut r = Run::new();
        r.send(Event::FlagsChanged { code: LEFT_SHIFT, flags: SHIFT | DEVICE_LEFT_SHIFT });
        r.key(code('g'), SHIFT, LAT);
        r.send(Event::FlagsChanged { code: LEFT_SHIFT, flags: 0 });
        assert_eq!(r.tap(LEFT_SHIFT), Action::None);
    }

    #[test]
    fn a_slow_double_or_a_held_shift_is_not_a_gesture() {
        let mut r = Run::new();
        r.type_in("ab", LAT);
        r.tap(LEFT_SHIFT);
        r.wait(500);
        assert_eq!(r.tap(LEFT_SHIFT), Action::None);

        let mut r = Run::new();
        r.type_in("ab", LAT);
        r.tap(LEFT_SHIFT);
        r.send(Event::FlagsChanged { code: LEFT_SHIFT, flags: SHIFT | DEVICE_LEFT_SHIFT });
        r.wait(400);
        assert_eq!(r.send(Event::FlagsChanged { code: LEFT_SHIFT, flags: 0 }), Action::None);
    }

    #[test]
    fn left_then_right_shift_is_a_double() {
        let mut r = Run::new();
        r.type_in("ab", LAT);
        r.tap(LEFT_SHIFT);
        assert!(matches!(r.tap(RIGHT_SHIFT), Action::Convert(_)));
    }

    #[test]
    fn a_chord_is_not_a_tap() {
        // ⌘ held, Shift tapped: a shortcut being built, not the convert key.
        let mut r = Run::new();
        r.type_in("ab", LAT);
        for _ in 0..2 {
            r.send(Event::FlagsChanged { code: LEFT_SHIFT, flags: COMMAND | SHIFT | DEVICE_LEFT_SHIFT });
            r.send(Event::FlagsChanged { code: LEFT_SHIFT, flags: COMMAND });
        }
        assert_eq!(r.tap(LEFT_COMMAND), Action::None);
        assert!(matches!(r.double_shift(), Action::Convert(Target::Current(_))), "the word is still there");
    }

    #[test]
    fn single_and_sided_gestures() {
        let mut r = Run::with(Gesture::Option);
        r.type_in("ab", LAT);
        assert!(matches!(r.tap(LEFT_OPTION), Action::Convert(_)));

        let mut r = Run::with(Gesture::RightOption);
        r.type_in("ab", LAT);
        assert_eq!(r.tap(LEFT_OPTION), Action::None);
        assert!(matches!(r.tap(RIGHT_OPTION), Action::Convert(_)));

        let mut r = Run::with(Gesture::RightCommand);
        r.type_in("ab", LAT);
        assert!(matches!(r.tap(RIGHT_COMMAND), Action::Convert(_)));

        let mut r = Run::with(Gesture::DoubleOption);
        r.type_in("ab", LAT);
        assert_eq!(r.tap(LEFT_OPTION), Action::None);
        assert!(matches!(r.tap(LEFT_OPTION), Action::Convert(_)));
    }

    #[test]
    fn the_gesture_parses_from_config() {
        assert_eq!(Gesture::parse("double_shift"), Some(Gesture::DoubleShift));
        assert_eq!(Gesture::parse("right_command"), Some(Gesture::RightCommand));
        assert_eq!(Gesture::parse("shift"), None);
    }

    #[test]
    fn convert_right_after_a_fix_is_an_undo() {
        let mut r = Run::new();
        r.type_in("ghbdtn ", LAT);
        r.keys.fixed(r.t, false);
        match r.double_shift() {
            Action::Convert(Target::Last { typed, undo }) => {
                assert!(undo);
                assert_eq!(typed.layout, CYR, "it reads in the layout the fix switched to");
            }
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn no_undo_after_a_while_or_after_another_key() {
        let mut r = Run::new();
        r.type_in("ghbdtn ", LAT);
        r.keys.fixed(r.t, false);
        r.wait(6000);
        assert!(matches!(r.double_shift(), Action::Convert(Target::Last { undo: false, .. })));

        let mut r = Run::new();
        r.type_in("ghbdtn ", LAT);
        r.keys.fixed(r.t, false);
        r.type_in(" ", CYR);
        assert!(matches!(r.double_shift(), Action::Convert(Target::Last { undo: false, .. })));
    }

    #[test]
    fn typing_on_after_a_convert_continues_the_word() {
        let mut r = Run::new();
        r.type_in("ghbd", LAT);
        assert!(matches!(r.double_shift(), Action::Convert(Target::Current(_))));
        r.keys.converted(Which::Current);
        let t = word(r.type_in("tn ", CYR));
        assert_eq!(t.word, keys_of("ghbdtn"), "the layout switch is not a mid-word change");
        assert_eq!(t.layout, CYR);
    }
}
