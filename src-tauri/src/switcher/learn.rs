//! What the convert key teaches (G2.12).
//!
//! Taking a fix back means "never do that to this word"; converting a word the switcher left
//! alone means "do it yourself next time". Both go to config.json, where they can be read and
//! deleted (`run.rs` writes them). Nothing else is remembered: no counts, no other words.

use super::detect::{decide, is_typo_free, is_word_shaped, Decision, Lists, Speller, Word, MIN_LETTERS};
use super::engine::{lang, Render};
use super::keys::{Origin, Target, Typed};

/// A word is named by its lowercase reading as typed, before any fix.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Lesson {
    Never { typed: String, other: String },
    /// `sure` is false for a real word ("рун"): one convert may be a one-off, so the caller
    /// waits for a second before it is always fixed.
    Always { typed: String, other: String, sure: bool },
    /// Converted and converted back: as if nothing had been said.
    Forget { typed: String },
}

impl Lesson {
    pub fn typed(&self) -> &str {
        match self {
            Self::Never { typed, .. } | Self::Always { typed, .. } | Self::Forget { typed } => typed,
        }
    }

    /// Put it into the two lists; the last word on a word wins. Whether anything changed.
    pub fn apply(&self, never: &mut Vec<String>, always: &mut Vec<String>) -> bool {
        fn drop(list: &mut Vec<String>, words: &[&String]) -> bool {
            let before = list.len();
            list.retain(|w| !words.iter().any(|x| w.trim().to_lowercase() == **x));
            list.len() != before
        }
        fn add(list: &mut Vec<String>, word: &String) -> bool {
            let new = !list.iter().any(|w| w.trim().to_lowercase() == *word);
            if new {
                list.push(word.clone());
            }
            new
        }
        match self {
            Self::Never { typed, .. } => drop(always, &[typed]) | add(never, typed),
            Self::Always { typed, other, sure } => drop(never, &[typed, other]) | (*sure && add(always, typed)),
            Self::Forget { typed } => drop(always, &[typed]),
        }
    }
}

/// `typed` in the layout it is in now, and in the other one.
fn readings(word: &Typed, layouts: &impl Render) -> (String, String) {
    (
        layouts.render(word.layout, &word.word).to_lowercase(),
        layouts.render(word.layout.other(), &word.word).to_lowercase(),
    )
}

/// The word came out as `typed` and the user wants `other`. `None` when the switcher would
/// have done it anyway (it may not here: a terminal, no text field), or when it isn't a word.
fn always(word: &Typed, was: super::layout::Script, layouts: &impl Render, lists: &Lists, speller: &impl Speller) -> Option<Lesson> {
    let (typed_lang, other_lang) = (lang(was)?, lang(was.other())?);
    let typed = layouts.render(was, &word.word);
    let other = layouts.render(was.other(), &word.word);
    if word.word.len() < MIN_LETTERS || !is_word_shaped(&other, other_lang) {
        return None;
    }
    if decide(Word { typed: &typed, typed_lang, other: &other, other_lang }, lists, speller) == Decision::Switch {
        return None;
    }
    let (typed, other) = (typed.to_lowercase(), other.to_lowercase());
    let sure = !is_typo_free(speller, &typed, typed_lang);
    Some(Lesson::Always { typed, other, sure })
}

/// The convert key was pressed on `target`, which is still as it was before.
pub fn from_convert(target: &Target, layouts: &impl Render, lists: &Lists, speller: &impl Speller) -> Option<Lesson> {
    let (word, finished) = match target {
        Target::Current(t) => (t, false),
        Target::Last { typed, .. } => (typed, true),
        Target::Symbols(_) | Target::Selection => return None,
    };
    let (now, after) = readings(word, layouts);
    match word.origin {
        Origin::Fixed => Some(Lesson::Never { typed: after, other: now }),
        Origin::Taught => Some(Lesson::Forget { typed: after }),
        // Half a word teaches nothing; `from_word` asks again when it ends.
        Origin::Typed | Origin::Restored if finished => always(word, word.layout, layouts, lists, speller),
        _ => None,
    }
}

/// A word ended. If the convert key was pressed while it was being typed, now it is whole.
pub fn from_word(word: &Typed, layouts: &impl Render, lists: &Lists, speller: &impl Speller) -> Option<Lesson> {
    (word.origin == Origin::Converted).then(|| always(word, word.layout.other(), layouts, lists, speller)).flatten()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::switcher::detect::Lang;
    use crate::switcher::keys::SPACE;
    use crate::switcher::layout::{Key, Script};

    /// Keycode n is the n-th letter of each alphabet.
    struct Toy;
    const LAT: &str = "abcdefghijklmnopqrstuvwxyz";
    const CYR: &str = "фисвуапршолдьтщзйкыегмцчня";
    impl Render for Toy {
        fn render(&self, script: Script, keys: &[Key]) -> String {
            let abc = if script == Script::Latin { LAT } else { CYR };
            keys.iter().map(|k| abc.chars().nth(k.code as usize).unwrap()).collect()
        }
    }
    struct Dict(&'static [&'static str]);
    impl Speller for Dict {
        fn is_word(&self, w: &str, _: Lang) -> bool {
            self.0.contains(&w)
        }
    }
    const DICT: Dict = Dict(&["привет", "кун", "rey"]);

    fn word(s: &str, layout: Script, origin: Origin) -> Typed {
        let abc = if layout == Script::Latin { LAT } else { CYR };
        let word = s.chars().map(|c| Key::plain(abc.chars().position(|x| x == c).unwrap() as u16)).collect();
        Typed { layout, carry: None, word, trailing: vec![Key::plain(SPACE)], origin }
    }
    fn last(s: &str, layout: Script, origin: Origin) -> Option<Lesson> {
        from_convert(&Target::Last { typed: word(s, layout, origin), undo: false }, &Toy, &Lists::default(), &DICT)
    }
    const C: Script = Script::Cyrillic;
    const L: Script = Script::Latin;

    #[test]
    fn taking_a_fix_back_means_never() {
        // "abd" came out as "фив" by a fix; it goes back to "abd".
        assert_eq!(last("фив", C, Origin::Fixed), Some(Lesson::Never { typed: "abd".into(), other: "фив".into() }));
    }

    #[test]
    fn converting_a_word_by_hand_means_always() {
        // "зк" is no word: once is enough. "кун" is: wait for the second time.
        let always = |typed: &str, other: &str, sure| Some(Lesson::Always { typed: typed.into(), other: other.into(), sure });
        assert_eq!(last("зк", C, Origin::Typed), always("зк", "pr", true));
        assert_eq!(last("кун", C, Origin::Typed), always("кун", "rey", false));
        // Taken back, then converted after all.
        assert_eq!(last("зк", C, Origin::Restored), always("зк", "pr", true));
        // Pressed while typing: nothing yet, then the whole word at its end.
        let half = Target::Current(word("з", C, Origin::Typed));
        assert_eq!(from_convert(&half, &Toy, &Lists::default(), &DICT), None);
        let end = word("pr", L, Origin::Converted);
        assert_eq!(from_word(&end, &Toy, &Lists::default(), &DICT), always("зк", "pr", true));
        for origin in [Origin::Typed, Origin::Fixed, Origin::Taught, Origin::Restored] {
            assert_eq!(from_word(&word("pr", L, origin), &Toy, &Lists::default(), &DICT), None, "{origin:?}");
        }
    }

    #[test]
    fn converting_back_forgets() {
        assert_eq!(last("pr", L, Origin::Taught), Some(Lesson::Forget { typed: "зк".into() }));
    }

    #[test]
    fn the_last_word_on_a_word_wins() {
        let (mut never, mut always) = (vec!["Git".to_string()], vec![]);
        let teach = Lesson::Always { typed: "зк".into(), other: "pr".into(), sure: true };
        assert!(teach.apply(&mut never, &mut always));
        assert!(!teach.apply(&mut never, &mut always), "known already");
        assert_eq!((never.len(), always.as_slice()), (1, &["зк".to_string()][..]));
        Lesson::Never { typed: "зк".into(), other: "pr".into() }.apply(&mut never, &mut always);
        assert_eq!((never.as_slice(), always.len()), (&["Git".to_string(), "зк".to_string()][..], 0));
        // Not sure yet: no longer forbidden, not yet automatic.
        Lesson::Always { typed: "зк".into(), other: "pr".into(), sure: false }.apply(&mut never, &mut always);
        assert_eq!((never.as_slice(), always.len()), (&["Git".to_string()][..], 0));
        teach.apply(&mut never, &mut always);
        assert!(Lesson::Forget { typed: "зк".into() }.apply(&mut never, &mut always));
        assert!(always.is_empty());
        // Written by hand, with a capital.
        Lesson::Always { typed: "пше".into(), other: "git".into(), sure: true }.apply(&mut never, &mut always);
        assert!(never.is_empty());
    }

    #[test]
    fn what_the_switcher_does_anyway_is_not_a_lesson() {
        assert_eq!(last("ghbdtn", L, Origin::Typed), None);
        assert_eq!(last("в", C, Origin::Typed), None, "one letter");
    }
}
