//! The detector probe (Epic G, G1.3): runs the switch rule over real words with macOS's own
//! spell checker, and says whether it is good and fast enough to sit in the keystroke path.
//!
//!     cargo run --release --example switch_probe [-- <dir>]
//!
//! `<dir>` holds `en.txt` and `ru.txt`, one word per line, most frequent first; by default
//! `evals/.out/switcher`, which `scripts/switch-corpus.py` fills. Hard cases come from
//! `docs/switcher-hard-cases.tsv`. Prints a summary and PASS/FAIL per G1 guardrail, and writes
//! every false switch and miss to `<dir>/probe.txt` and `<dir>/probe.json`.
//!
//! Layouts load on the main thread (Text Input Sources abort anywhere else); the decisions run
//! on a worker thread, where the tap will call them, with a speller made on that thread. A
//! sample is checked again on the main thread to catch a spell checker that answers
//! differently off main.

#[cfg(not(target_os = "macos"))]
fn main() {
    eprintln!("switch_probe needs macOS");
}

#[cfg(target_os = "macos")]
fn main() {
    probe::run();
}

#[cfg(target_os = "macos")]
mod probe {
    use redpen_lib::switcher::detect::{decide, Decision, Lang, Speller, Word};
    use redpen_lib::switcher::layout::Layout;
    use redpen_lib::switcher::spell::MacSpeller;
    use std::collections::{BTreeMap, HashSet};
    use std::path::{Path, PathBuf};
    use std::time::{Duration, Instant};

    const TOP: usize = 5000;
    const MAX_FALSE_SWITCHES: usize = 10;
    const MIN_CATCH: f64 = 0.95;
    const MIN_CATCH_LETTERS: usize = 3;
    const P99_BUDGET: Duration = Duration::from_millis(5);

    /// One word in one direction, with what the rule said and how long it took.
    #[derive(Clone, serde::Serialize)]
    struct Case {
        lang: &'static str,
        word: String,
        typed: String,
        other: String,
        decision: String,
        #[serde(skip)]
        switched: bool,
        #[serde(skip)]
        took: Duration,
    }

    struct Layouts {
        us: Layout,
        ru: Layout,
    }

    impl Layouts {
        fn own(&self, lang: Lang) -> &Layout {
            match lang {
                Lang::En => &self.us,
                Lang::Ru => &self.ru,
            }
        }
        fn foreign(&self, lang: Lang) -> &Layout {
            match lang {
                Lang::En => &self.ru,
                Lang::Ru => &self.us,
            }
        }
    }

    fn other_lang(lang: Lang) -> Lang {
        match lang {
            Lang::En => Lang::Ru,
            Lang::Ru => Lang::En,
        }
    }

    fn label(d: Decision) -> String {
        match d {
            Decision::Switch => "switch".into(),
            Decision::Keep(k) => format!("keep: {k:?}"),
        }
    }

    /// `word` typed in its own layout (`right`) or in the other one, as the rule sees it.
    fn case(layouts: &Layouts, speller: &impl Speller, lang: Lang, word: &str, right: bool) -> Option<Case> {
        let keys = layouts.own(lang).keys_for(word)?;
        let foreign = layouts.foreign(lang).render(&keys);
        let (typed, typed_lang, other, other_lang_) = if right {
            (word.to_string(), lang, foreign, other_lang(lang))
        } else {
            (foreign, other_lang(lang), word.to_string(), lang)
        };
        let none = HashSet::new();
        let start = Instant::now();
        let d = decide(Word { typed: &typed, typed_lang, other: &other, other_lang: other_lang_ }, &none, speller);
        let took = start.elapsed();
        Some(Case {
            lang: lang.code(),
            word: word.to_string(),
            typed,
            other,
            decision: label(d),
            switched: d == Decision::Switch,
            took,
        })
    }

    fn read_words(path: &Path) -> Vec<String> {
        let text = std::fs::read_to_string(path).unwrap_or_else(|e| {
            eprintln!("can't read {}: {e}\nrun scripts/switch-corpus.py first", path.display());
            std::process::exit(2);
        });
        text.lines().map(str::trim).filter(|l| !l.is_empty()).take(TOP).map(String::from).collect()
    }

    struct Hard {
        lang: Lang,
        word: String,
        wrong: String,
        note: String,
    }

    fn read_hard(path: &Path) -> Vec<Hard> {
        let text = std::fs::read_to_string(path).expect("docs/switcher-hard-cases.tsv");
        text.lines()
            .filter(|l| !l.starts_with('#') && !l.trim().is_empty())
            .filter_map(|l| {
                let mut f = l.split('\t');
                let lang = match f.next()? {
                    "en" => Lang::En,
                    "ru" => Lang::Ru,
                    _ => return None,
                };
                Some(Hard {
                    lang,
                    word: f.next()?.to_string(),
                    wrong: f.next().unwrap_or("either").to_string(),
                    note: f.next().unwrap_or("").to_string(),
                })
            })
            .collect()
    }

    fn percentile(sorted: &[Duration], p: f64) -> Duration {
        if sorted.is_empty() {
            return Duration::ZERO;
        }
        let i = ((sorted.len() as f64 - 1.0) * p).round() as usize;
        sorted[i]
    }

    fn ms(d: Duration) -> String {
        format!("{:.3} ms", d.as_secs_f64() * 1000.0)
    }

    #[derive(serde::Serialize)]
    struct HardRow {
        lang: &'static str,
        word: String,
        expected: String,
        note: String,
        right: String,
        wrong_typed: String,
        wrong: String,
        ok: bool,
    }

    #[derive(serde::Serialize)]
    struct Report {
        words: BTreeMap<&'static str, usize>,
        false_switches: Vec<Case>,
        misses: Vec<Case>,
        catches: BTreeMap<&'static str, (usize, usize)>,
        keep_reasons_right: BTreeMap<String, usize>,
        keep_reasons_wrong: BTreeMap<String, usize>,
        latency_ms: BTreeMap<&'static str, f64>,
        unrenderable: Vec<String>,
        main_thread_mismatches: Vec<String>,
        hard: Vec<HardRow>,
        guardrails: Vec<(String, bool, String)>,
    }

    pub fn run() {
        let args: Vec<String> = std::env::args().skip(1).collect();
        // `--check en word…`: what the spell checker says about single words, for debugging.
        if args.first().map(String::as_str) == Some("--check") {
            let lang = if args.get(1).map(String::as_str) == Some("ru") { Lang::Ru } else { Lang::En };
            let speller = MacSpeller::new();
            for w in &args[2..] {
                println!("{} {w}: {}", lang.code(), speller.is_word(w, lang));
            }
            return;
        }
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..");
        let dir = std::env::args().nth(1).map(PathBuf::from).unwrap_or_else(|| root.join("evals/.out/switcher"));

        // Main thread: layouts, and the spell checker's answers for a sample.
        let layouts = Layouts {
            us: Layout::by_id("com.apple.keylayout.US").expect("U.S. layout is installed"),
            ru: Layout::by_id("com.apple.keylayout.Russian").expect("Russian layout is installed"),
        };
        let main_speller = MacSpeller::new();
        if !main_speller.has_both() {
            eprintln!("the system spell checker lacks en or ru");
            std::process::exit(2);
        }
        let en = read_words(&dir.join("en.txt"));
        let ru = read_words(&dir.join("ru.txt"));
        let hard = read_hard(&root.join("docs/switcher-hard-cases.tsv"));
        let sample: Vec<(Lang, String)> = en
            .iter()
            .step_by(25)
            .map(|w| (Lang::En, w.clone()))
            .chain(ru.iter().step_by(25).map(|w| (Lang::Ru, w.clone())))
            .collect();
        let on_main: Vec<bool> = sample.iter().map(|(l, w)| main_speller.is_word(w, *l)).collect();

        let worker = std::thread::spawn(move || {
            let speller = MacSpeller::new();
            // The first check connects to the spell service; time it apart from the rest.
            let start = Instant::now();
            speller.is_word("hello", Lang::En);
            let first = start.elapsed();
            let off_main: Vec<bool> = sample.iter().map(|(l, w)| speller.is_word(w, *l)).collect();
            let mismatches: Vec<String> = sample
                .iter()
                .zip(on_main.iter().zip(&off_main))
                .filter(|(_, (a, b))| a != b)
                .map(|((l, w), (a, _))| format!("{} {w}: main says {a}", l.code()))
                .collect();

            let total = (en.len() + ru.len()) * 2;
            let mut done = 0usize;
            let mut cases_right = Vec::new();
            let mut cases_wrong = Vec::new();
            let mut unrenderable = Vec::new();
            for (lang, words) in [(Lang::En, &en), (Lang::Ru, &ru)] {
                for word in words {
                    for right in [true, false] {
                        match case(&layouts, &speller, lang, word, right) {
                            Some(c) if right => cases_right.push(c),
                            Some(c) => cases_wrong.push(c),
                            None if right => unrenderable.push(format!("{} {word}", lang.code())),
                            None => {}
                        }
                        done += 1;
                        if done.is_multiple_of(2000) {
                            println!("PROGRESS {done}/{total}");
                        }
                    }
                }
            }

            let hard_rows: Vec<HardRow> = hard
                .iter()
                .filter_map(|h| {
                    let right = case(&layouts, &speller, h.lang, &h.word, true)?;
                    let wrong = case(&layouts, &speller, h.lang, &h.word, false)?;
                    let ok = !right.switched
                        && match h.wrong.as_str() {
                            "switch" => wrong.switched,
                            "keep" => !wrong.switched,
                            _ => true,
                        };
                    Some(HardRow {
                        lang: h.lang.code(),
                        word: h.word.clone(),
                        expected: h.wrong.clone(),
                        note: h.note.clone(),
                        right: right.decision,
                        wrong_typed: wrong.typed,
                        wrong: wrong.decision,
                        ok,
                    })
                })
                .collect();
            (first, mismatches, cases_right, cases_wrong, unrenderable, hard_rows, en, ru)
        });
        let (first, mismatches, right, wrong, unrenderable, hard_rows, en, ru) =
            worker.join().expect("the worker thread panicked");

        report(&dir, first, mismatches, right, wrong, unrenderable, hard_rows, &en, &ru);
    }

    #[allow(clippy::too_many_arguments)]
    fn report(
        dir: &Path,
        first: Duration,
        mismatches: Vec<String>,
        right: Vec<Case>,
        wrong: Vec<Case>,
        unrenderable: Vec<String>,
        hard: Vec<HardRow>,
        en: &[String],
        ru: &[String],
    ) {
        let false_switches: Vec<Case> = right.iter().filter(|c| c.switched).cloned().collect();
        let eligible: Vec<&Case> = wrong.iter().filter(|c| c.word.chars().count() >= MIN_CATCH_LETTERS).collect();
        let misses: Vec<Case> = eligible.iter().filter(|c| !c.switched).map(|&c| c.clone()).collect();

        let mut catches = BTreeMap::new();
        for lang in ["en", "ru"] {
            let all = eligible.iter().filter(|c| c.lang == lang).count();
            let hit = eligible.iter().filter(|c| c.lang == lang && c.switched).count();
            catches.insert(lang, (hit, all));
        }
        let reasons = |cases: &[Case]| {
            let mut m = BTreeMap::new();
            for c in cases.iter().filter(|c| !c.switched) {
                *m.entry(c.decision.clone()).or_insert(0usize) += 1;
            }
            m
        };
        let keep_reasons_right = reasons(&right);
        let keep_reasons_wrong = reasons(&misses);

        let mut times: Vec<Duration> = right.iter().chain(&wrong).map(|c| c.took).collect();
        times.sort();
        let (p50, p99, max) = (percentile(&times, 0.5), percentile(&times, 0.99), *times.last().unwrap_or(&Duration::ZERO));
        let mut latency_ms = BTreeMap::new();
        for (k, v) in [("first", first), ("p50", p50), ("p99", p99), ("max", max)] {
            latency_ms.insert(k, v.as_secs_f64() * 1000.0);
        }

        let fs_en = false_switches.iter().filter(|c| c.lang == "en").count();
        let fs_ru = false_switches.iter().filter(|c| c.lang == "ru").count();
        let rate = |(hit, all): (usize, usize)| if all == 0 { 0.0 } else { hit as f64 / all as f64 };
        let (c_en, c_ru) = (catches["en"], catches["ru"]);
        let hard_bad = hard.iter().filter(|h| !h.ok).count();
        let guardrails = vec![
            (
                "No wrong switches".to_string(),
                fs_en <= MAX_FALSE_SWITCHES && fs_ru <= MAX_FALSE_SWITCHES,
                format!("{fs_en} of {} English, {fs_ru} of {} Russian (limit {MAX_FALSE_SWITCHES} each)", en.len(), ru.len()),
            ),
            (
                "Catches".to_string(),
                rate(c_en) >= MIN_CATCH && rate(c_ru) >= MIN_CATCH,
                format!(
                    "English {:.1}% ({}/{}), Russian {:.1}% ({}/{}), words of {MIN_CATCH_LETTERS}+ letters (need 95%)",
                    rate(c_en) * 100.0,
                    c_en.0,
                    c_en.1,
                    rate(c_ru) * 100.0,
                    c_ru.0,
                    c_ru.1
                ),
            ),
            (
                "Fast enough for the tap".to_string(),
                p99 <= P99_BUDGET && mismatches.is_empty(),
                format!(
                    "off main: p50 {}, p99 {}, max {}, first call {}; {} of the main-thread sample answered differently",
                    ms(p50),
                    ms(p99),
                    ms(max),
                    ms(first),
                    mismatches.len()
                ),
            ),
            (
                "Hard cases".to_string(),
                hard_bad == 0,
                format!("{} of {} as expected; Roman still has to read them", hard.len() - hard_bad, hard.len()),
            ),
        ];

        let mut out = String::new();
        let mut line = |s: String| {
            println!("{s}");
            out.push_str(&s);
            out.push('\n');
        };
        line(format!("words: {} English, {} Russian; {} could not be typed on their layout", en.len(), ru.len(), unrenderable.len()));
        line("keep reasons, right layout:".into());
        for (k, v) in &keep_reasons_right {
            line(format!("  {v:>6}  {k}"));
        }
        line("keep reasons, wrong layout (misses):".into());
        for (k, v) in &keep_reasons_wrong {
            line(format!("  {v:>6}  {k}"));
        }
        for (name, pass, actual) in &guardrails {
            // The hard cases are Roman's to read; the probe only counts them.
            let verdict = match (name.as_str(), *pass) {
                ("Hard cases", _) => "READ",
                (_, true) => "PASS",
                (_, false) => "FAIL",
            };
            line(format!("{verdict} {name}: {actual}"));
        }
        let summary = out.clone();

        let mut detail = summary;
        detail.push_str("\n== false switches (typed in the right layout, the rule would switch)\n");
        for c in &false_switches {
            detail.push_str(&format!("{}\t{}\t→ {}\n", c.lang, c.typed, c.other));
        }
        detail.push_str("\n== misses (typed in the wrong layout, 3+ letters, the rule would keep)\n");
        for c in &misses {
            detail.push_str(&format!("{}\t{}\t{}\t{}\n", c.lang, c.typed, c.word, c.decision));
        }
        detail.push_str("\n== hard cases (lang, word, expected when typed wrong, right-layout decision, wrong-layout typed, decision)\n");
        for h in &hard {
            detail.push_str(&format!(
                "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\n",
                if h.ok { "ok" } else { "BAD" },
                h.lang,
                h.word,
                h.expected,
                h.right,
                h.wrong_typed,
                h.wrong,
                h.note
            ));
        }
        if !mismatches.is_empty() {
            detail.push_str("\n== main vs worker thread disagreements\n");
            for m in &mismatches {
                detail.push_str(&format!("{m}\n"));
            }
        }
        if !unrenderable.is_empty() {
            detail.push_str("\n== words with a character not on their own layout\n");
            for u in &unrenderable {
                detail.push_str(&format!("{u}\n"));
            }
        }
        std::fs::write(dir.join("probe.txt"), detail).expect("write probe.txt");

        let mut words = BTreeMap::new();
        words.insert("en", en.len());
        words.insert("ru", ru.len());
        let report = Report {
            words,
            false_switches,
            misses,
            catches,
            keep_reasons_right,
            keep_reasons_wrong,
            latency_ms,
            unrenderable,
            main_thread_mismatches: mismatches,
            hard,
            guardrails,
        };
        std::fs::write(dir.join("probe.json"), serde_json::to_string_pretty(&report).unwrap()).expect("write probe.json");
        println!("details: {}", dir.join("probe.txt").display());
    }
}
