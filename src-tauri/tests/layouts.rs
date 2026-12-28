//! The real U.S. and Russian layouts, through `UCKeyTranslate` (G1.1).
//!
//! No test harness: Text Input Sources abort the process (SIGABRT) when called off the main
//! thread, and libtest runs every `#[test]` on a worker thread. So this is a plain `main`
//! that runs each check on the main thread. Both layouts ship with macOS, enabled or not, so
//! it runs on CI too.

#[cfg(target_os = "macos")]
fn main() {
    use redpen_lib::switcher::keys::{DIGITS, SEPARATORS, SYMBOLS};
    use redpen_lib::switcher::layout::{Key, Layout, Pair, Script};

    let us = Layout::by_id("com.apple.keylayout.US").expect("U.S. layout is installed");
    let ru = Layout::by_id("com.apple.keylayout.Russian").expect("Russian layout is installed");

    let pair = Pair::new(
        Layout::by_id("com.apple.keylayout.US").unwrap(),
        Layout::by_id("com.apple.keylayout.Russian").unwrap(),
    );
    let minus = Key { code: 27, shift: false, caps: false };
    let f = Key { code: 3, shift: false, caps: false };
    let checks: Vec<(&str, bool)> = vec![
        ("U.S. reads as Latin", us.script == Script::Latin),
        ("Russian reads as Cyrillic", ru.script == Script::Cyrillic),
        ("ghbdtn → привет", ru.render(&us.keys_for("ghbdtn").unwrap()) == "привет"),
        ("руддщ → hello", us.render(&ru.keys_for("руддщ").unwrap()) == "hello"),
        // х ж э б ю sit on [ ; ' , . on the Mac Russian layout.
        ("хорошо → [jhjij", us.render(&ru.keys_for("хорошо").unwrap()) == "[jhjij"),
        ("[jhjij → хорошо", ru.render(&us.keys_for("[jhjij").unwrap()) == "хорошо"),
        ("жэбю round-trips", ru.render(&us.keys_for(&us.render(&ru.keys_for("жэбю").unwrap())).unwrap()) == "жэбю"),
        ("ё has a key", ru.keys_for("ё").is_some()),
        ("capitals carry over", us.render(&ru.keys_for("Привет").unwrap()) == "Ghbdtn"),
        ("Cyrillic is off the U.S. layout", us.keys_for("привет").is_none()),
        ("Latin is off the Russian layout", ru.keys_for("hello").is_none()),
        // "-" is "-" on both, so it says nothing about the layout; a letter does.
        ("- could be either layout", pair.script_by_char(minus, '-').is_none()),
        ("а is Russian", pair.script_by_char(f, 'а') == Some(Script::Cyrillic)),
        ("f is U.S.", pair.script_by_char(f, 'f') == Some(Script::Latin)),
        ("ƒ is neither", pair.script_by_char(f, 'ƒ') == Some(Script::Other)),
        // The symbol pairs, as typed on Russian and as meant (G2, 2026-12-22).
        ("symbol pairs read ЭЭ -Ю =Ю Б- on Russian", SYMBOLS.map(|p| ru.render(&p)) == ["ЭЭ", "-Ю", "=Ю", "Б-"]),
        ("symbol pairs read \"\" -> => <- on U.S.", SYMBOLS.map(|p| us.render(&p)) == ["\"\"", "->", "=>", "<-"]),
        ("separators read Жюб on Russian", ru.render(&SEPARATORS) == "Жюб"),
        ("separators read :., on U.S.", us.render(&SEPARATORS) == ":.,"),
        ("digits are the same on both", [&us, &ru].iter().all(|l| l.render(&DIGITS.map(Key::plain)) == "01234567890123456789")),
    ];

    let mut failed = 0;
    for (name, ok) in &checks {
        println!("{} {name}", if *ok { "ok  " } else { "FAIL" });
        failed += usize::from(!ok);
    }
    if failed > 0 {
        eprintln!("{failed} of {} layout checks failed", checks.len());
        std::process::exit(1);
    }
}

#[cfg(not(target_os = "macos"))]
fn main() {}
