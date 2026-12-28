//! What to do about a word: the plans a fix and a convert carry out (G2.3, G2.6).
//!
//! Pure: the layouts are a trait and the spell checker is `detect`'s, so the plan for every
//! case is tested here; `run.rs` only switches the layout and posts the keys a plan names.

use super::detect::{decide, Decision, Lang, Lists, Speller, Word};
use super::keys::{Origin, Target, Typed};
use super::layout::{Key, Script};
use std::collections::HashMap;

/// What a word's keys read as in a layout.
pub trait Render {
    fn render(&self, script: Script, keys: &[Key]) -> String;
}

/// How the switcher treats an app, `switcher_apps` in config.json.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    /// Fix words in text fields; the convert key works anywhere.
    Auto,
    /// The convert key only.
    Manual,
    /// Nothing at all.
    Off,
    /// Fix words without asking Accessibility whether a text field has focus, for apps
    /// that don't say. Only the ⌘/⌃ reset guards against shortcuts there.
    Trust,
}

impl Mode {
    pub fn parse(s: &str) -> Option<Self> {
        Some(match s {
            "auto" => Self::Auto,
            "manual" => Self::Manual,
            "off" => Self::Off,
            "trust" => Self::Trust,
            _ => return None,
        })
    }
}

/// Built-in modes, under whatever config.json says. Ghostty: Roman's call (#64). Telegram
/// reported no focused element in D1, so the text-field check would leave the switcher dead
/// where he types the most Russian; until the G2.4 probe finds something, it is trusted.
pub const DEFAULT_APPS: &[(&str, Mode)] = &[("com.mitchellh.ghostty", Mode::Manual), ("ru.keepcoder.Telegram", Mode::Trust)];

pub fn mode_for(bundle: &str, overrides: &HashMap<String, Mode>) -> Mode {
    overrides
        .get(bundle)
        .copied()
        .or_else(|| DEFAULT_APPS.iter().find(|(id, _)| *id == bundle).map(|(_, m)| *m))
        .unwrap_or(Mode::Auto)
}

pub fn lang(script: Script) -> Option<Lang> {
    match script {
        Script::Latin => Some(Lang::En),
        Script::Cyrillic => Some(Lang::Ru),
        Script::Other => None,
    }
}

/// One-letter words, lowercase: what a carried letter has to become for the fix to take it.
fn is_one_letter_word(s: &str, lang: Lang) -> bool {
    let s = s.to_lowercase();
    match lang {
        Lang::En => s == "a" || s == "i",
        Lang::Ru => ["а", "в", "и", "к", "о", "с", "у", "я"].contains(&s.as_str()),
    }
}

/// Delete this many characters before the caret, switch to `switch_to`, then type `replay`
/// with the characters those keys make on `render_in`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Plan {
    pub delete: usize,
    pub switch_to: Script,
    pub replay: Vec<Key>,
    /// `switch_to`, except for a symbol pair: the layout stays, the characters are Latin.
    pub render_in: Script,
    /// For the journal and exceptions: the word as it read, and as it will.
    pub before: String,
    pub after: String,
    /// Whether the carried letter went along.
    pub with_carry: bool,
}

/// The context a fix is weighed in.
pub struct Context<'a> {
    pub mode: Mode,
    /// Whether the focused element is a text field; `None` when Accessibility didn't say.
    pub focus_is_text: Option<bool>,
    pub lists: &'a Lists,
}

/// Whether the app and the focused element let the switcher change text unasked.
pub fn allowed(ctx: &Context) -> bool {
    match ctx.mode {
        Mode::Auto => ctx.focus_is_text == Some(true),
        Mode::Trust => true,
        Mode::Manual | Mode::Off => false,
    }
}

/// A word just ended at a boundary (`Action::Word`): fix it, or `None` to let it be. The
/// boundary key is being held, so it is not deleted, only replayed last.
pub fn plan_fix(typed: &Typed, ctx: &Context, layouts: &impl Render, speller: &impl Speller) -> Option<Plan> {
    if !allowed(ctx) {
        return None;
    }
    plan_word(typed, ctx.lists, layouts, speller)
}

/// `plan_fix` without asking whether it may: what a fix would be.
pub fn plan_word(typed: &Typed, lists: &Lists, layouts: &impl Render, speller: &impl Speller) -> Option<Plan> {
    if matches!(typed.origin, Origin::Converted | Origin::Taught | Origin::Restored) {
        // The user set this one with the convert key: it stays.
        return None;
    }
    let (from, to) = (typed.layout, typed.layout.other());
    let (typed_lang, other_lang) = (lang(from)?, lang(to)?);
    let typed_text = layouts.render(from, &typed.word);
    let other_text = layouts.render(to, &typed.word);
    let word = Word { typed: &typed_text, typed_lang, other: &other_text, other_lang };
    if decide(word, lists, speller) != Decision::Switch {
        return None;
    }
    let carry = typed.carry.filter(|[letter, _]| is_one_letter_word(&layouts.render(to, &[*letter]), other_lang));
    let mut replay: Vec<Key> = carry.map(Vec::from).unwrap_or_default();
    replay.extend(&typed.word);
    let delete = replay.len();
    let before_carry = carry.map(|c| layouts.render(from, &c)).unwrap_or_default();
    let after_carry = carry.map(|c| layouts.render(to, &c)).unwrap_or_default();
    replay.extend(&typed.trailing);
    Some(Plan {
        delete,
        switch_to: to,
        render_in: to,
        replay,
        before: before_carry + &typed_text,
        after: after_carry + &other_text,
        with_carry: carry.is_some(),
    })
}

/// A symbol pair (`Action::Symbols`): its first key is on screen, the second is being held.
/// Both are typed again with their Latin characters, and the layout stays.
pub fn plan_symbols(pair: &Typed, layouts: &impl Render) -> Plan {
    let latin = pair.layout.other();
    Plan {
        delete: pair.word.len() - 1,
        switch_to: pair.layout,
        render_in: latin,
        replay: pair.word.clone(),
        before: layouts.render(pair.layout, &pair.word),
        after: layouts.render(latin, &pair.word),
        with_carry: false,
    }
}

/// The convert key. `None` when there is nothing typed to convert (the selection, G3.1) or
/// the layout is not one of the pair.
pub fn plan_convert(target: &Target, layouts: &impl Render) -> Option<Plan> {
    let (typed, include_carry) = match target {
        // The word being typed, without the letter before it: the caret is mid-word, and the
        // letter is a word of its own.
        Target::Current(t) => (t, false),
        // An undo takes back exactly what the fix did: `Keys::fixed` already dropped the
        // carry if the fix left it alone.
        Target::Last { typed, undo: true } => (typed, true),
        Target::Last { typed, undo: false } => {
            let to = lang(typed.layout.other())?;
            let ok = typed.carry.is_some_and(|[l, _]| is_one_letter_word(&layouts.render(typed.layout.other(), &[l]), to));
            (typed, ok)
        }
        Target::Symbols(pair) => {
            return Some(Plan {
                delete: pair.word.len(),
                switch_to: pair.layout,
                render_in: pair.layout,
                replay: pair.word.clone(),
                before: layouts.render(pair.layout.other(), &pair.word),
                after: layouts.render(pair.layout, &pair.word),
                with_carry: false,
            })
        }
        Target::Selection => return None,
    };
    let (from, to) = (typed.layout, typed.layout.other());
    lang(from)?;
    let mut keys: Vec<Key> = if include_carry { typed.carry.map(Vec::from).unwrap_or_default() } else { Vec::new() };
    keys.extend(&typed.word);
    keys.extend(&typed.trailing);
    Some(Plan {
        delete: keys.len(),
        switch_to: to,
        render_in: to,
        before: layouts.render(from, &keys),
        after: layouts.render(to, &keys),
        replay: keys,
        with_carry: include_carry && typed.carry.is_some(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::switcher::keys::SPACE;

    /// A toy pair: keycode n is the n-th letter of each alphabet; 49 is a space.
    struct Toy;
    const LAT: &str = "abcdefghijklmnopqrstuvwxyz";
    const CYR: &str = "фисвуапршолдьтщзйкыегмцчня";
    impl Render for Toy {
        fn render(&self, script: Script, keys: &[Key]) -> String {
            keys.iter()
                .map(|k| {
                    if k.code == SPACE {
                        return ' ';
                    }
                    let abc = if script == Script::Latin { LAT } else { CYR };
                    let c = abc.chars().nth(k.code as usize).unwrap_or('?');
                    if k.shift {
                        c.to_uppercase().next().unwrap()
                    } else {
                        c
                    }
                })
                .collect()
        }
    }

    struct Dict(&'static [&'static str]);
    impl Speller for Dict {
        fn is_word(&self, w: &str, _: Lang) -> bool {
            self.0.contains(&w)
        }
    }
    const DICT: Dict = Dict(&["привет", "дума", "hello", "я"]);

    fn keys(s: &str, abc: &str) -> Vec<Key> {
        s.chars()
            .map(|c| {
                let lower = c.to_lowercase().next().unwrap();
                let code = abc.chars().position(|x| x == lower).unwrap() as u16;
                Key { code, shift: c.is_uppercase(), caps: false }
            })
            .collect()
    }
    fn lat(s: &str) -> Vec<Key> {
        keys(s, LAT)
    }
    fn space() -> Key {
        Key::plain(SPACE)
    }
    fn typed(word: &str, carry: Option<&str>) -> Typed {
        Typed { layout: Script::Latin, carry: carry.map(|c| [lat(c)[0], space()]), word: lat(word), trailing: vec![space()], origin: Origin::Typed }
    }
    fn ctx(mode: Mode, focus: Option<bool>, lists: &Lists) -> Context<'_> {
        Context { mode, focus_is_text: focus, lists }
    }

    // "ghbdtn" on the Toy pair reads "привет" only if the toy alphabets line up; build the
    // Latin word from the Cyrillic one instead.
    fn lat_for(cyr: &str) -> String {
        cyr.chars().map(|c| LAT.chars().nth(CYR.chars().position(|x| x == c).unwrap()).unwrap()).collect()
    }

    #[test]
    fn a_word_typed_in_the_wrong_layout_is_fixed() {
        let ex = Lists::default();
        let w = lat_for("привет");
        let p = plan_fix(&typed(&w, None), &ctx(Mode::Auto, Some(true), &ex), &Toy, &DICT).unwrap();
        assert_eq!(p.after, "привет");
        assert_eq!(p.delete, 6, "the held boundary is not on screen yet");
        assert_eq!(p.replay.len(), 7, "but it is replayed");
        assert_eq!(p.switch_to, Script::Cyrillic);
    }

    #[test]
    fn auto_mode_needs_a_text_field() {
        let ex = Lists::default();
        let w = lat_for("привет");
        for focus in [None, Some(false)] {
            assert_eq!(plan_fix(&typed(&w, None), &ctx(Mode::Auto, focus, &ex), &Toy, &DICT), None);
        }
        assert!(plan_fix(&typed(&w, None), &ctx(Mode::Trust, None, &ex), &Toy, &DICT).is_some());
        for mode in [Mode::Manual, Mode::Off] {
            assert_eq!(plan_fix(&typed(&w, None), &ctx(mode, Some(true), &ex), &Toy, &DICT), None);
        }
    }

    #[test]
    fn a_word_set_by_hand_is_not_fixed_back() {
        let ex = Lists::default();
        for origin in [Origin::Converted, Origin::Taught, Origin::Restored] {
            let t = Typed { origin, ..typed(&lat_for("привет"), None) };
            assert_eq!(plan_fix(&t, &ctx(Mode::Auto, Some(true), &ex), &Toy, &DICT), None, "{origin:?}");
        }
    }

    #[test]
    fn a_one_letter_word_before_goes_along() {
        let ex = Lists::default();
        let p = plan_fix(&typed(&lat_for("дума"), Some(&lat_for("я"))), &ctx(Mode::Auto, Some(true), &ex), &Toy, &DICT).unwrap();
        assert_eq!(p.after, "я дума");
        assert_eq!(p.delete, 2 + 4);
        assert!(p.with_carry);
    }

    #[test]
    fn a_letter_that_is_no_word_there_stays() {
        let ex = Lists::default();
        // "п" is not a one-letter Russian word.
        let p = plan_fix(&typed(&lat_for("дума"), Some(&lat_for("п"))), &ctx(Mode::Auto, Some(true), &ex), &Toy, &DICT).unwrap();
        assert_eq!(p.after, "дума");
        assert_eq!(p.delete, 4);
        assert!(!p.with_carry);
    }

    #[test]
    fn a_word_right_as_typed_or_in_the_exceptions_stays() {
        let ex = Lists::default();
        assert_eq!(plan_fix(&typed("hello", None), &ctx(Mode::Auto, Some(true), &ex), &Toy, &DICT), None);
        let ex = Lists { never: [lat_for("привет")].into(), ..Default::default() };
        assert_eq!(plan_fix(&typed(&lat_for("привет"), None), &ctx(Mode::Auto, Some(true), &ex), &Toy, &DICT), None);
    }

    #[test]
    fn convert_the_current_word_without_the_letter_before() {
        let t = Typed { trailing: vec![], ..typed(&lat_for("дум"), Some(&lat_for("я"))) };
        let p = plan_convert(&Target::Current(t), &Toy).unwrap();
        assert_eq!((p.delete, p.after.as_str()), (3, "дум"));
    }

    #[test]
    fn convert_the_last_word_with_its_boundary() {
        let p = plan_convert(&Target::Last { typed: typed(&lat_for("дума"), Some(&lat_for("я"))), undo: false }, &Toy).unwrap();
        assert_eq!(p.after, "я дума ");
        assert_eq!(p.delete, 7);
        assert_eq!(p.replay.len(), 7);
    }

    #[test]
    fn an_undo_takes_back_what_the_fix_did() {
        let t = Typed { layout: Script::Cyrillic, carry: None, word: keys("привет", CYR), trailing: vec![space()], origin: Origin::Fixed };
        let p = plan_convert(&Target::Last { typed: t, undo: true }, &Toy).unwrap();
        assert_eq!(p.before, "привет ");
        assert_eq!(p.after, format!("{} ", lat_for("привет")));
    }

    #[test]
    fn a_symbol_pair_is_retyped_in_latin_and_the_layout_stays() {
        let pair = Typed { layout: Script::Cyrillic, carry: None, word: lat("ab"), trailing: vec![], origin: Origin::Typed };
        let p = plan_symbols(&pair, &Toy);
        assert_eq!(p.delete, 1, "the second key is held");
        assert_eq!((p.switch_to, p.render_in), (Script::Cyrillic, Script::Latin));
        assert_eq!((p.before.as_str(), p.after.as_str()), ("фи", "ab"));
        let undo = plan_convert(&Target::Symbols(pair), &Toy).unwrap();
        assert_eq!(undo.delete, 2);
        assert_eq!((undo.switch_to, undo.render_in), (Script::Cyrillic, Script::Cyrillic));
        assert_eq!((undo.before.as_str(), undo.after.as_str()), ("ab", "фи"));
    }

    #[test]
    fn the_selection_is_not_planned_here() {
        assert_eq!(plan_convert(&Target::Selection, &Toy), None);
    }

    #[test]
    fn app_modes_layer_config_over_defaults() {
        let mut o = HashMap::new();
        assert_eq!(mode_for("com.mitchellh.ghostty", &o), Mode::Manual);
        assert_eq!(mode_for("com.apple.TextEdit", &o), Mode::Auto);
        o.insert("com.mitchellh.ghostty".to_string(), Mode::Off);
        assert_eq!(mode_for("com.mitchellh.ghostty", &o), Mode::Off);
        assert_eq!(Mode::parse("trust"), Some(Mode::Trust));
    }
}
