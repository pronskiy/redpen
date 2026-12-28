mod accessibility;
mod anchor;
mod capture;
mod config;
mod doublecopy;
mod llm;
mod panel;
pub mod switcher;
mod update;

use config::{Config, ConfigStore};
use llm::InFlight;
use tauri::menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem};
use tauri::Emitter;
use tauri::tray::TrayIconBuilder;
use tauri::Manager;
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut, ShortcutState};
use tauri_plugin_opener::OpenerExt;

/// Debug builds show a snippet so you can see capture working; release builds never print
/// the user's writing to a log.
fn preview(text: &str) -> String {
    #[cfg(debug_assertions)]
    {
        let one_line: String = text.chars().take(60).collect::<String>().replace('\n', " ");
        let ellipsis = if text.chars().count() > 60 { "…" } else { "" };
        format!(": {one_line:?}{ellipsis}")
    }
    #[cfg(not(debug_assertions))]
    {
        let _ = text;
        String::new()
    }
}

/// Dismissing must *abort*, not just hide. A hidden window with a live request keeps
/// generating tokens you are no longer reading, and billing for them.
/// The part of the config the card draws with. Sent whole on every change, so the webview
/// never has to merge partial updates.
#[derive(Clone, serde::Serialize)]
struct UiSettings {
    font_size: u8,
    correction_style: String,
}

impl UiSettings {
    fn of(config: &Config) -> Self {
        Self { font_size: config.font_size, correction_style: config.correction_style.clone() }
    }
}

/// The webview asks for this on load — it cannot rely on an event fired before it existed.
#[tauri::command]
fn ui_settings(app: tauri::AppHandle) -> UiSettings {
    UiSettings::of(&app.state::<ConfigStore>().current().config)
}

/// C1.4: the onboarding panel's button.
#[tauri::command]
fn open_accessibility_settings(app: tauri::AppHandle) {
    if let Err(e) = app.opener().open_url(accessibility::SETTINGS_URL, None::<&str>) {
        eprintln!("[redpen] could not open Accessibility settings: {e}");
    }
}

/// Where the selection is, for the card (Epic D), with what the app answered in the log.
fn located() -> Option<anchor::Rect> {
    let started = std::time::Instant::now();
    let found = anchor::selection_anchor();
    let ms = started.elapsed().as_millis();
    match found {
        Some((rect, tier)) => {
            println!("[redpen] anchor: {tier:?} {:.0}×{:.0} in {ms} ms", rect.w, rect.h);
            Some(rect)
        }
        None => {
            println!("[redpen] anchor: none in {ms} ms, at the mouse");
            None
        }
    }
}

/// The card's Copy button: the translation without its notes.
#[tauri::command]
fn copy_text(text: String) -> bool {
    let ok = capture::MacClipboard.write_text(&text);
    println!("[redpen] copied {} chars from the card{}", text.chars().count(), if ok { "" } else { " — pasteboard refused" });
    ok
}

/// The webview reports what is selected in the card, so a grabbed ⌘C knows what to copy.
#[tauri::command]
fn card_selection(app: tauri::AppHandle, text: String) {
    panel::set_selection(&app, text);
}

/// ⌘C while the card has a selection. Only reachable while panel::set_selection holds the grab.
fn copy_card_selection(app: &tauri::AppHandle) {
    let text = panel::selection();
    if text.is_empty() {
        return;
    }
    if copy_text(text) {
        let _ = app.emit("card-copied", ());
    }
}

#[tauri::command]
fn dismiss(app: tauri::AppHandle) {
    let aborted = app.state::<InFlight>().abort();
    panel::hide(&app);
    println!("[redpen] dismissed{}", if aborted { " — request aborted" } else { "" });
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_nspanel::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .invoke_handler(tauri::generate_handler![
            card_selection,
            copy_text,
            dismiss,
            open_accessibility_settings,
            ui_settings,
            update::install_update
        ])
        .setup(|app| {
            // Accessory policy: no Dock icon, no app menu, and the app never becomes the
            // active application. Epic B rests on this — a regular-policy app steals focus
            // the moment its window shows, which is the one thing redpen must never do to
            // the app you are typing in.
            #[cfg(target_os = "macos")]
            app.set_activation_policy(tauri::ActivationPolicy::Accessory);

            let cfg_path = Config::path();
            let _ = Config::ensure_exists(&cfg_path);
            let store = ConfigStore::new(cfg_path.clone());
            let cfg = store.current().config;
            app.manage(store.clone());
            app.manage(InFlight::default());
            app.manage(update::Pending::default());

            // ---- tray ----------------------------------------------------------------
            let open_config = MenuItem::with_id(app, "open_config", "Open Config…", true, None::<&str>)?;
            let check_updates =
                MenuItem::with_id(app, "check_updates", "Check for Updates…", true, None::<&str>)?;
            let quit = MenuItem::with_id(app, "quit", "Quit redpen", true, None::<&str>)?;
            let sep = PredefinedMenuItem::separator(app)?;
            // Epic G: on/off lives in state.json, not config.json (decision #62), and starts off.
            let switcher_dir = switcher::dir();
            let switcher_on = switcher::load_enabled(&switcher_dir);
            let switcher_item =
                CheckMenuItem::with_id(app, "switcher", "Layout Switcher", true, switcher_on, None::<&str>)?;
            let sep2 = PredefinedMenuItem::separator(app)?;
            let menu =
                Menu::with_items(app, &[&switcher_item, &sep2, &open_config, &check_updates, &sep, &quit])?;
            #[cfg(target_os = "macos")]
            {
                let item = switcher_item.clone();
                switcher::run::init(switcher_dir.clone(), switcher::Settings::from_config(&cfg), move |status| {
                    let _ = item.set_text(status.label());
                    let _ = item.set_checked(*status != switcher::run::Status::Off);
                });
                if switcher_on {
                    switcher::run::set_enabled(true);
                }
            }
            let toggle_item = switcher_item.clone();

            // C1.5 — the menu bar needs a *template* image: pure black plus alpha, which macOS
            // recolours for the light and dark bar. The bundle icon cannot be reused here (it did
            // used to be) because colour art is drawn as-is and looks wrong in both appearances.
            // Art is regenerated by scripts/build-icons.sh; include_image! decodes it at compile
            // time, so this needs no image-png feature on tauri.
            TrayIconBuilder::with_id("redpen")
                .icon(tauri::include_image!("icons/tray-template.png"))
                .icon_as_template(true)
                .tooltip("redpen")
                .menu(&menu)
                .show_menu_on_left_click(true)
                .on_menu_event(move |app, event| match event.id.as_ref() {
                    "quit" => app.exit(0),
                    "switcher" => {
                        let on = !switcher::load_enabled(&switcher::dir());
                        switcher::save_enabled(&switcher::dir(), on);
                        let _ = toggle_item.set_checked(on);
                        #[cfg(target_os = "macos")]
                        switcher::run::set_enabled(on);
                    }
                    "check_updates" => update::check_from_tray(app),
                    "open_config" => {
                        let path = Config::path();
                        if let Err(e) = Config::ensure_exists(&path) {
                            eprintln!("[redpen] could not create config: {e}");
                            return;
                        }
                        if let Err(e) = app.opener().open_path(path.to_string_lossy(), None::<&str>) {
                            eprintln!("[redpen] could not open config: {e}");
                        }
                    }
                    _ => {}
                })
                .build(app)?;

            // ---- global hotkey -------------------------------------------------------
            // A1.2 only logs. A1.3 replaces the body with capture::selection().
            app.handle().plugin(
                tauri_plugin_global_shortcut::Builder::new()
                    .with_handler(|_app, shortcut, event| {
                        if event.state() != ShortcutState::Pressed {
                            return;
                        }
                        // Only registered while the panel is up (panel::want_escape).
                        if *shortcut == panel::escape() {
                            dismiss(_app.clone());
                            return;
                        }
                        // Only registered while the card has a selection (panel::set_selection).
                        if *shortcut == panel::copy() {
                            copy_card_selection(_app);
                            return;
                        }
                        // Off the hotkey thread: capture sleeps ~50ms and can poll for a
                        // full 2s under secure input. Doing that inline would stall the UI
                        // and swallow the next press.
                        let app = _app.clone();

                        // C1.3: show up front, not after capture. Waiting for capture *and*
                        // the first token would put the panel on screen ~1.4 s after the
                        // press; the C1 guardrail is 300 ms. This is only safe because B1.2
                        // made the panel non-activating — the synthetic ⌘C still lands in
                        // the app the user is typing in. Before B1 it would have copied
                        // from our own empty window.
                        //
                        // panel::* hop to the main thread internally; AppKit window calls
                        // from this thread are a hard crash (decision #28).
                        //
                        // The claim above is *almost* true, and the gap is the first-press
                        // bug: the panel's very first show does activate us (12 ms of work
                        // and a frontmost that flips to "redpen"; 0 ms and no flip on every
                        // show after). So the focus check cannot live here, before the show
                        // — it has to run per ⌘C attempt, below.
                        let shows_before = panel::shows_so_far();
                        // Epic D: ask where the selection is *before* the show, which can
                        // move focus for a frame. Bounded by anchor::BUDGET.
                        panel::position_at(&app, located());
                        panel::show(&app);
                        let _ = app.emit(llm::EVENT_START, "critique");

                        std::thread::spawn(move || {
                            // Let the show land first. Its *first* run activates the app, so
                            // firing ⌘C before then races an activation we are about to have
                            // to undo — and losing that race is the whole bug.
                            panel::wait_for_show(shows_before, std::time::Duration::from_millis(250));

                            let focus_app = app.clone();
                            // Capture's synthetic ⌘C must not read as a double ⌘C (Epic F).
                            doublecopy::capture_started();
                            let captured = capture::selection(move || {
                                // Re-checked before every attempt, because the panel may have
                                // stolen focus since the last one. A no-op unless we really
                                // are the active app.
                                panel::yield_focus_to_source(&focus_app);
                                panel::wait_until_not_frontmost(std::time::Duration::from_millis(250));
                            });
                            doublecopy::capture_finished();
                            match captured {
                                Ok(text) => {
                                    println!("[redpen] captured {} chars{}", text.chars().count(), preview(&text));
                                    let loaded = app.state::<ConfigStore>().current();
                                    let request = llm::Request::critique(&loaded);
                                    let handle = tauri::async_runtime::spawn(llm::run(
                                        app.clone(),
                                        loaded,
                                        request,
                                        text,
                                    ));
                                    app.state::<InFlight>().set(handle);
                                }
                                Err(e) => {
                                    // The panel is already up, so this reaches the user
                                    // rather than only the log.
                                    eprintln!("[redpen] capture failed: {e}");
                                    let _ = app.emit(llm::EVENT_ERROR, e.to_string());
                                }
                            }
                        });
                    })
                    .build(),
            )?;

            match cfg.hotkey.parse::<Shortcut>() {
                Ok(shortcut) => match app.global_shortcut().register(shortcut) {
                    Ok(()) => println!("[redpen] hotkey registered: {}", cfg.hotkey),
                    // Almost always means another app already owns the combination.
                    Err(e) => eprintln!("[redpen] could not register {}: {e}", cfg.hotkey),
                },
                Err(e) => eprintln!(
                    "[redpen] hotkey {:?} is not parseable ({e}); expected e.g. \"Alt+Cmd+E\"",
                    cfg.hotkey
                ),
            }

            // ---- hot reload ---------------------------------------------------------
            // Watches config.json *and* the prompt file it points at (decision #23). The
            // hotkey re-registers live, which is also the visible proof reload works.
            let handle = app.handle().clone();
            if let Err(e) = config::watch(store, move |old, new| {
                if old.config.hotkey != new.config.hotkey {
                    if let Ok(previous) = old.config.hotkey.parse::<Shortcut>() {
                        let _ = handle.global_shortcut().unregister(previous);
                    }
                    match new.config.hotkey.parse::<Shortcut>() {
                        Ok(next) => match handle.global_shortcut().register(next) {
                            Ok(()) => println!("[redpen] hotkey rebound: {} -> {}", old.config.hotkey, new.config.hotkey),
                            Err(err) => eprintln!("[redpen] could not bind {}: {err}", new.config.hotkey),
                        },
                        Err(err) => eprintln!("[redpen] hotkey {:?} is not parseable ({err})", new.config.hotkey),
                    }
                }
                if old.config.switcher_key != new.config.switcher_key
                    || old.config.switcher_exceptions != new.config.switcher_exceptions
                    || old.config.switcher_always != new.config.switcher_always
                    || old.config.switcher_apps != new.config.switcher_apps
                    || old.config.switcher_delays != new.config.switcher_delays
                {
                    println!("[redpen] switcher settings reloaded");
                    #[cfg(target_os = "macos")]
                    switcher::run::update(switcher::Settings::from_config(&new.config));
                }
                if old.config.model != new.config.model {
                    println!("[redpen] model: {} -> {}", old.config.model, new.config.model);
                }
                if old.config.effort != new.config.effort {
                    println!("[redpen] effort: {} -> {}", old.config.effort, new.config.effort);
                }
                if old.system_prompt != new.system_prompt {
                    println!("[redpen] prompt reloaded ({} chars)", new.system_prompt.chars().count());
                }
                if old.config.font_size != new.config.font_size {
                    println!("[redpen] font size: {} -> {}", old.config.font_size, new.config.font_size);
                }
                if old.config.correction_style != new.config.correction_style {
                    println!("[redpen] correction style: {} -> {}", old.config.correction_style, new.config.correction_style);
                }
                if old.config.font_size != new.config.font_size
                    || old.config.correction_style != new.config.correction_style
                {
                    let _ = handle.emit("ui-settings", UiSettings::of(&new.config));
                }
                if old.config.translate_model != new.config.translate_model
                    || old.config.translate_effort != new.config.translate_effort
                {
                    println!(
                        "[redpen] translation: {}/{} -> {}/{}",
                        old.config.translate_model, old.config.translate_effort,
                        new.config.translate_model, new.config.translate_effort
                    );
                }
                if old.translate_prompt != new.translate_prompt {
                    println!("[redpen] translate prompt reloaded ({} chars)", new.translate_prompt.chars().count());
                }
                if old.config.api_key != new.config.api_key {
                    println!("[redpen] api key updated");   // never print the key itself
                }
            }) {
                eprintln!("[redpen] hot reload unavailable: {e}");
            }

            // C1.4: surface a missing permission at launch, not on the first silent
            // capture failure.
            #[cfg(target_os = "macos")]
            if !accessibility::is_trusted() {
                println!("[redpen] Accessibility permission missing — showing onboarding");
                let onboarding = app.handle().clone();
                std::thread::spawn(move || {
                    // Let the webview finish loading before asking it to render.
                    std::thread::sleep(std::time::Duration::from_millis(400));
                    panel::position_at_mouse(&onboarding);
                    panel::show(&onboarding);
                    let _ = onboarding.emit("needs-accessibility", ());
                });
            }

            // The window is created hidden (tauri.conf.json `visible: false`) so it can be
            // converted to an NSPanel *before* its first show. Converting after the first
            // show costs one frame of focus theft — see step B1.1.
            let window = app
                .get_webview_window("main")
                .expect("window `main` is declared in tauri.conf.json");

            // B1.1: convert while still hidden. After the first show is one frame too late.
            match panel::convert(&window) {
                Ok(()) => println!("[redpen] window converted to a non-activating NSPanel"),
                Err(e) => eprintln!("[redpen] panel conversion failed: {e}"),
            }

            // B1.4: the panel can never become key, so the webview never sees a keystroke.
            // Dismissal has to be observed at the system level instead.
            let dismiss_handle = app.handle().clone();
            panel::install_dismissal(app.handle(), move || {
                let aborted = dismiss_handle.state::<InFlight>().abort();
                panel::hide(&dismiss_handle);
                if aborted {
                    println!("[redpen] dismissed — request aborted");
                }
            });
            // Epic F: double ⌘C translates. The card shows only once there is text: unlike
            // ⌥⌘E, a double ⌘C on nothing is likely an accident and gets no card at all.
            let translate_app = app.handle().clone();
            doublecopy::install(move |baseline| {
                let app = translate_app.clone();
                let pressed_at = std::time::Instant::now();
                std::thread::spawn(move || {
                    let ms = std::time::Duration::from_millis;
                    let Some(text) =
                        doublecopy::copied_text(&capture::MacClipboard, baseline, ms(300), ms(5), ms(20))
                    else {
                        println!("[redpen] double ⌘C, but no text was copied");
                        return;
                    };
                    println!("[redpen] double ⌘C: {} chars{}", text.chars().count(), preview(&text));
                    panel::position_at(&app, located());
                    panel::show(&app);
                    let _ = app.emit(llm::EVENT_START, "translation");
                    let loaded = app.state::<ConfigStore>().current();
                    let request = llm::Request { pressed_at: Some(pressed_at), ..llm::Request::translation(&loaded) };
                    let handle = tauri::async_runtime::spawn(llm::run(app.clone(), loaded, request, text));
                    // Replaces, and aborts, whatever the card was doing.
                    app.state::<InFlight>().set(handle);
                });
            });

            println!(
                "[redpen] main window ready · visible={:?} · config={}",
                window.is_visible(),
                Config::path().display()
            );

            Ok(())
        })
        .on_window_event(|window, event| {
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                api.prevent_close();
                let _ = window.hide();
                window.app_handle().state::<InFlight>().abort();
            }
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
