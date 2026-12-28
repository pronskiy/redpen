//! The words where frequency changes the switcher's mind (G2.11), into
//! `data/switcher-ties.tsv`.
//!
//! Types every word of the frequency lists on its own layout and asks the spelling rule. Two
//! kinds matter: a string the rule would switch although people do write it about as often as
//! the other reading ("ey"/"ун"), and a word it keeps although the other reading is a word a
//! hundred times commoner ("рун"/"hey"). Out of a million words that is some 1,500, so they
//! are shipped instead of the 16 MB of lists.
//!
//!     scripts/switch-freq.py && cargo run --release --example switch_ties

#[cfg(not(target_os = "macos"))]
fn main() {
    eprintln!("switch_ties needs macOS");
}

#[cfg(target_os = "macos")]
fn main() {
    use redpen_lib::switcher::detect::{by_spelling, Decision, Keep, Lang, Word};
    use redpen_lib::switcher::layout::Layout;
    use redpen_lib::switcher::spell::MacSpeller;
    use std::collections::HashMap;
    use std::path::PathBuf;

    /// Keep what was typed if the other reading is not at least this much commoner (Zipf: 1 is
    /// ten times). In 10,000 words typed right, weighted by frequency, wrong fixes fall from
    /// 7.6 to 1.2 in English and from 5.6 to 0.6 in Russian; in 10,000 typed wrong it misses 9
    /// more Russian words and 3 more English ones.
    const KEEP_BELOW: f64 = 1.0;
    /// Switch a correctly spelled word only if the other reading is this much commoner.
    const SWITCH_FROM: f64 = 2.0;
    /// The lists stop at 1.0; a word that isn't there is taken to be just under.
    const UNLISTED: f64 = 1.0;
    /// Never changed for being rare, whatever the numbers say: "5 шт" and "ща" are everyday
    /// Russian that the lists undercount (Roman, 2026-12-28).
    const AS_TYPED: [&str; 2] = ["шт", "ща"];

    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../evals/.out/switcher");
    let us = Layout::by_id("com.apple.keylayout.US").expect("U.S. layout is installed");
    let ru = Layout::by_id("com.apple.keylayout.Russian").expect("Russian layout is installed");
    let read = |lang: &str| -> Vec<(String, f64)> {
        let path = dir.join(format!("freq-{lang}.tsv"));
        let text = std::fs::read_to_string(&path).unwrap_or_else(|e| {
            eprintln!("can't read {}: {e}\nrun scripts/switch-freq.py first", path.display());
            std::process::exit(2);
        });
        text.lines().filter_map(|l| l.split_once('\t')).filter_map(|(w, z)| Some((w.to_string(), z.parse().ok()?))).collect()
    };
    let (en, russian) = (read("en"), read("ru"));

    let rows = std::thread::spawn(move || {
        let speller = MacSpeller::new();
        let maps: [HashMap<&str, f64>; 2] = [&en, &russian].map(|l| l.iter().map(|(w, z)| (w.as_str(), *z)).collect());
        let total = en.len() + russian.len();
        let mut done = 0usize;
        let mut rows = Vec::new();
        for (words, own, foreign, lang, other_lang, others) in
            [(&en, &us, &ru, Lang::En, Lang::Ru, &maps[1]), (&russian, &ru, &us, Lang::Ru, Lang::En, &maps[0])]
        {
            for (typed, z) in words {
                done += 1;
                if done.is_multiple_of(50_000) {
                    println!("PROGRESS {done}/{total}");
                }
                let Some(keys) = own.keys_for(typed) else { continue };
                let other = foreign.render(&keys);
                let word = Word { typed, typed_lang: lang, other: &other, other_lang };
                let ahead = others.get(other.as_str()).copied().unwrap_or(0.0) - z;
                let kind = match by_spelling(word, true, &speller) {
                    // Asked twice: about once in a million the system checker passes nonsense.
                    Decision::Switch if ahead < KEEP_BELOW && by_spelling(word, true, &speller) == Decision::Switch => "keep",
                    Decision::Keep(Keep::TypedIsWord)
                        if ahead >= SWITCH_FROM
                            && !AS_TYPED.contains(&typed.as_str())
                            && by_spelling(word, false, &speller) == Decision::Switch =>
                    {
                        "switch"
                    }
                    _ => continue,
                };
                rows.push(format!("{kind}\t{typed}\t{other}\t{z:.2}\t{:.2}", ahead + z));
            }
            // Words the checker knows and the lists don't, so rare are they: "зге" for "put".
            // Found from the other side, by typing the common words on this layout.
            let (common, mine) = if lang == Lang::En { (&russian, &maps[0]) } else { (&en, &maps[1]) };
            for (other, oz) in common.iter().filter(|(_, z)| *z >= UNLISTED + SWITCH_FROM) {
                let Some(typed) = foreign.keys_for(other).map(|keys| own.render(&keys)) else { continue };
                if mine.contains_key(typed.as_str()) {
                    continue;
                }
                let word = Word { typed: &typed, typed_lang: lang, other, other_lang };
                if by_spelling(word, true, &speller) == Decision::Keep(Keep::TypedIsWord)
                    && by_spelling(word, false, &speller) == Decision::Switch
                {
                    rows.push(format!("switch\t{typed}\t{other}\t-\t{oz:.2}"));
                }
            }
        }
        rows
    })
    .join()
    .expect("the worker thread panicked");
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("data/switcher-ties.tsv");
    let header = "\
# Words where frequency overrules spelling in the layout switcher. Generated: see
# examples/switch_ties.rs. Columns: decision, as typed, the other reading, Zipf frequency of each.
# Derived from wordfreq 3.1.1 by Robyn Speer (https://github.com/rspeer/wordfreq), whose word
# frequency data is CC BY-SA 4.0; this file is under the same licence:
# https://creativecommons.org/licenses/by-sa/4.0/
";
    std::fs::write(&path, format!("{header}{}\n", rows.join("\n"))).expect("the table is writable");
    println!("{} rows → {}", rows.len(), path.display());
}
