//! The detector's dictionary: macOS's own spell checker (decision #61).
//!
//! Nothing to ship or license, and on Roman's Mac it has both `en` and `ru`. Each check is a
//! call to the system spell service, so the probe (G1.3) measures what it costs before the
//! tap ever waits on it.

use super::detect::{Lang, Speller};
use objc2::rc::Retained;
use objc2_app_kit::NSSpellChecker;
use objc2_foundation::{NSNotFound, NSString};

pub struct MacSpeller {
    checker: Retained<NSSpellChecker>,
    en: Retained<NSString>,
    ru: Retained<NSString>,
}

impl MacSpeller {
    pub fn new() -> Self {
        Self {
            checker: NSSpellChecker::sharedSpellChecker(),
            en: NSString::from_str(Lang::En.code()),
            ru: NSString::from_str(Lang::Ru.code()),
        }
    }

    /// Whether the system has a dictionary for both languages.
    pub fn has_both(&self) -> bool {
        let langs: Vec<String> = self.checker.availableLanguages().iter().map(|s| s.to_string()).collect();
        let has = |code: &str| langs.iter().any(|l| l == code || l.starts_with(&format!("{code}_")));
        has("en") && has("ru")
    }
}

impl Default for MacSpeller {
    fn default() -> Self {
        Self::new()
    }
}

impl Speller for MacSpeller {
    fn is_word(&self, word: &str, lang: Lang) -> bool {
        let s = NSString::from_str(word);
        let language = match lang {
            Lang::En => &self.en,
            Lang::Ru => &self.ru,
        };
        let miss = unsafe {
            self.checker.checkSpellingOfString_startingAt_language_wrap_inSpellDocumentWithTag_wordCount(
                &s,
                0,
                Some(language),
                false,
                0,
                std::ptr::null_mut(),
            )
        };
        miss.location == NSNotFound as usize
    }
}
