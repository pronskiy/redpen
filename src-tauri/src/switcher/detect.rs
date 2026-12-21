//! Was this word typed in the wrong layout? (G1.2)
//!
//! Pure: the dictionary is a trait, so every clause is tested with a fake one, and the probe
//! (and later the tap) plugs in macOS's spell checker. The rule is conservative on purpose
//! (decision #61): Roman uses it daily from the first build, and a miss costs one press of
//! the convert key while a wrong switch costs trust. So it switches only when both readings
//! agree: what was typed is not a word, and the same keys in the other layout are one.

use std::collections::HashSet;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Lang {
    En,
    Ru,
}

impl Lang {
    /// The language code the spell checker knows.
    pub fn code(self) -> &'static str {
        match self {
            Lang::En => "en",
            Lang::Ru => "ru",
        }
    }

    fn owns(self, c: char) -> bool {
        match self {
            Lang::En => c.is_ascii_alphabetic(),
            Lang::Ru => ('\u{0400}'..='\u{04FF}').contains(&c),
        }
    }
}

pub trait Speller {
    /// Whether `word` is spelled correctly in `lang`.
    fn is_word(&self, word: &str, lang: Lang) -> bool;
}

/// One word, read both ways: as it came out in the active layout, and as the same keys
/// would have come out in the other one.
#[derive(Clone, Copy, Debug)]
pub struct Word<'a> {
    pub typed: &'a str,
    pub typed_lang: Lang,
    pub other: &'a str,
    pub other_lang: Lang,
}

/// Why a word is left alone. The probe counts these, so a bad threshold shows up by name.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Keep {
    TooShort,
    Exception,
    /// One letter over and over: "eee" from a mail client's archive shortcut (bug 1).
    Repeated,
    /// The other reading has something no word of that language has: a digit, a slash, a
    /// letter of the wrong script. URLs, paths, codes, number plates all land here.
    NotLetters,
    /// The other reading has no vowel. The spell checkers take "vdl" and "cd" as words
    /// (abbreviations, most likely), which made lowercase "мвд" and "св" switch in the probe.
    NoVowel,
    /// Two to five capitals in the other reading: more likely an abbreviation than a word.
    Abbreviation,
    TypedIsWord,
    OtherIsNotWord,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Decision {
    Switch,
    Keep(Keep),
}

/// Words shorter than this are never switched on their own. One-letter words are common in
/// Russian (в, и, с, к, у, о, а, я), but one letter says nothing about the layout; G2 carries
/// one back with the word after it instead.
pub const MIN_LETTERS: usize = 2;

/// `exceptions` hold lowercase words, in either reading.
pub fn decide(word: Word, exceptions: &HashSet<String>, speller: &impl Speller) -> Decision {
    let Word { typed, typed_lang, other, other_lang } = word;
    if typed.chars().count() < MIN_LETTERS {
        return Decision::Keep(Keep::TooShort);
    }
    if exceptions.contains(&typed.to_lowercase()) || exceptions.contains(&other.to_lowercase()) {
        return Decision::Keep(Keep::Exception);
    }
    if is_repeated(typed) {
        return Decision::Keep(Keep::Repeated);
    }
    if !is_word_shaped(other, other_lang) {
        return Decision::Keep(Keep::NotLetters);
    }
    if !has_vowel(other, other_lang) {
        return Decision::Keep(Keep::NoVowel);
    }
    if is_abbreviation(other) {
        return Decision::Keep(Keep::Abbreviation);
    }
    // Skips a spell check when what was typed can't be a word anyway ("[jhjij"), which is
    // most wrong-layout Russian: half the time per decision on exactly the words that matter.
    if is_word_shaped(typed, typed_lang) && speller.is_word(typed, typed_lang) {
        return Decision::Keep(Keep::TypedIsWord);
    }
    if !known(speller, other, other_lang) {
        return Decision::Keep(Keep::OtherIsNotWord);
    }
    Decision::Switch
}

/// Whether the other reading is a word, or a name typed all lowercase: the checker rejects
/// "london" and "москва", and those were most of the probe's misses (G1.3). Only for the other
/// reading and only from 3 letters: the checkers take any capitalised pair of letters ("Lf",
/// "Шы") and some odd triples ("Еру", which would have kept "the" typed on the Russian
/// layout), and on the typed side that only costs catches.
fn known(speller: &impl Speller, s: &str, lang: Lang) -> bool {
    if speller.is_word(s, lang) {
        return true;
    }
    let mut chars = s.chars();
    match chars.next() {
        Some(first) if s.chars().count() >= 3 && s.chars().all(|c| !c.is_uppercase()) => {
            let title: String = first.to_uppercase().chain(chars).collect();
            title != s && speller.is_word(&title, lang)
        }
        _ => false,
    }
}

fn is_repeated(s: &str) -> bool {
    let mut chars = s.chars().flat_map(char::to_lowercase);
    match chars.next() {
        Some(first) => chars.all(|c| c == first),
        None => false,
    }
}

/// Letters of the language's own script, with a hyphen or (in English) an apostrophe allowed
/// between letters: "кто-то", "don't".
fn is_word_shaped(s: &str, lang: Lang) -> bool {
    let chars: Vec<char> = s.chars().collect();
    let letters = chars.iter().filter(|&&c| lang.owns(c)).count();
    if letters < MIN_LETTERS {
        return false;
    }
    chars.iter().enumerate().all(|(i, &c)| {
        let inside = i > 0 && i + 1 < chars.len();
        lang.owns(c) || (inside && (c == '-' || (c == '\'' && lang == Lang::En)))
    })
}

fn has_vowel(s: &str, lang: Lang) -> bool {
    let vowels = match lang {
        Lang::En => "aeiouy",
        Lang::Ru => "аеёиоуыэюя",
    };
    s.chars().flat_map(char::to_lowercase).any(|c| vowels.contains(c))
}

fn is_abbreviation(s: &str) -> bool {
    let n = s.chars().count();
    (2..=5).contains(&n) && s.chars().all(|c| c.is_uppercase())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A dictionary of a few words per language.
    struct Fake(HashSet<(&'static str, Lang)>);

    impl Fake {
        fn new() -> Self {
            Self(
                [
                    ("hello", Lang::En),
                    ("git", Lang::En),
                    ("ok", Lang::En),
                    ("don't", Lang::En),
                    ("API", Lang::En),
                    ("привет", Lang::Ru),
                    ("как", Lang::Ru),
                    ("кто-то", Lang::Ru),
                    ("хорошо", Lang::Ru),
                    ("Привет", Lang::Ru),
                    // What the real checkers do: names only with a capital, any capitalised
                    // pair of letters, some odd triples, and consonant runs.
                    ("Москва", Lang::Ru),
                    ("the", Lang::En),
                    ("Еру", Lang::Ru),
                    ("Ab", Lang::En),
                    ("vdl", Lang::En),
                    ("утро", Lang::Ru),
                    // Not a word; the fake pretends, to have one that is a word both ways.
                    ("пше", Lang::Ru),
                ]
                .into_iter()
                .collect(),
            )
        }
    }

    impl Speller for Fake {
        fn is_word(&self, word: &str, lang: Lang) -> bool {
            self.0.contains(&(word, lang))
        }
    }

    fn en_typed(typed: &'static str, other: &'static str) -> Word<'static> {
        Word { typed, typed_lang: Lang::En, other, other_lang: Lang::Ru }
    }
    fn ru_typed(typed: &'static str, other: &'static str) -> Word<'static> {
        Word { typed, typed_lang: Lang::Ru, other, other_lang: Lang::En }
    }

    fn run(w: Word) -> Decision {
        decide(w, &HashSet::new(), &Fake::new())
    }

    #[test]
    fn a_russian_word_typed_on_the_us_layout_switches() {
        assert_eq!(run(en_typed("ghbdtn", "привет")), Decision::Switch);
        assert_eq!(run(en_typed("rfr", "как")), Decision::Switch);
    }

    #[test]
    fn an_english_word_typed_on_the_russian_layout_switches() {
        assert_eq!(run(ru_typed("руддщ", "hello")), Decision::Switch);
    }

    #[test]
    fn punctuation_keys_count_as_letters_of_the_other_layout() {
        assert_eq!(run(en_typed("[jhjij", "хорошо")), Decision::Switch);
    }

    #[test]
    fn capitals_carry_over() {
        assert_eq!(run(en_typed("Ghbdtn", "Привет")), Decision::Switch);
    }

    #[test]
    fn a_word_that_is_right_as_typed_stays() {
        assert_eq!(run(en_typed("git", "пше")), Decision::Keep(Keep::TypedIsWord));
        assert_eq!(run(ru_typed("утро", "enhj")), Decision::Keep(Keep::TypedIsWord));
    }

    #[test]
    fn both_unknown_stays() {
        assert_eq!(run(en_typed("ntcn", "тест")), Decision::Keep(Keep::OtherIsNotWord));
    }

    #[test]
    fn a_word_in_both_languages_stays() {
        // A word that is right as typed is never weighed against the other reading.
        assert_eq!(run(en_typed("git", "пше")), Decision::Keep(Keep::TypedIsWord));
    }

    #[test]
    fn one_letter_never_switches() {
        assert_eq!(run(en_typed("z", "я")), Decision::Keep(Keep::TooShort));
    }

    #[test]
    fn a_repeated_letter_is_a_shortcut_not_a_word() {
        // Mimestream's archive shortcut pressed over and over (bug 1).
        assert_eq!(run(en_typed("eeee", "уууу")), Decision::Keep(Keep::Repeated));
        assert_eq!(run(en_typed("EE", "УУ")), Decision::Keep(Keep::Repeated));
    }

    #[test]
    fn digits_paths_and_urls_are_not_words() {
        assert_eq!(run(en_typed("a1b2", "ф1и2")), Decision::Keep(Keep::NotLetters));
        assert_eq!(run(ru_typed("ршеезыЖ..", "https:..")), Decision::Keep(Keep::NotLetters));
        assert_eq!(run(en_typed("rjl/", "код.")), Decision::Keep(Keep::NotLetters));
    }

    #[test]
    fn hyphens_and_apostrophes_inside_a_word_are_fine() {
        assert_eq!(run(en_typed("rnj-nj", "кто-то")), Decision::Switch);
        assert_eq!(run(ru_typed("вщтэе", "don't")), Decision::Switch);
        assert_eq!(run(en_typed("-rnj", "-кто")), Decision::Keep(Keep::NotLetters));
    }

    #[test]
    fn short_capitals_read_as_an_abbreviation() {
        assert_eq!(run(ru_typed("ФЗШ", "API")), Decision::Keep(Keep::Abbreviation));
    }

    #[test]
    fn a_name_typed_all_lowercase_still_counts() {
        assert_eq!(run(en_typed("vjcrdf", "москва")), Decision::Switch);
    }

    #[test]
    fn what_was_typed_gets_no_capital() {
        // "Еру" passing would keep "the" typed on the Russian layout.
        assert_eq!(run(ru_typed("еру", "the")), Decision::Switch);
    }

    #[test]
    fn two_letters_get_no_capital_either() {
        assert_eq!(run(ru_typed("фи", "ab")), Decision::Keep(Keep::OtherIsNotWord));
    }

    #[test]
    fn a_reading_without_a_vowel_is_not_a_word() {
        assert_eq!(run(ru_typed("мвд", "vdl")), Decision::Keep(Keep::NoVowel));
    }

    #[test]
    fn exceptions_win_in_either_reading() {
        let ex: HashSet<String> = ["ghbdtn".to_string()].into_iter().collect();
        assert_eq!(decide(en_typed("ghbdtn", "привет"), &ex, &Fake::new()), Decision::Keep(Keep::Exception));
        let ex: HashSet<String> = ["привет".to_string()].into_iter().collect();
        assert_eq!(decide(en_typed("Ghbdtn", "Привет"), &ex, &Fake::new()), Decision::Keep(Keep::Exception));
    }
}
