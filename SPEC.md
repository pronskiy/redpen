# redpen — Technical Spec

**Author:** Roman Pronskiy · **Created:** 2026-08-26

> 📄 **This is a living document.** Status markers, decisions, and guardrail outcomes are meant to be updated as the work happens. See [How to Update This Document](#how-to-update-this-document) before editing.

### Changelog

| Date | Change | Author |
|------|--------|--------|
| 2026-08-26 | Initial spec created | Roman |
| 2026-08-26 | Added §1 Positioning vs Apple Intelligence; decision #13; sherlocking risk | Roman |
| 2026-08-26 | Reordered Epic A to A3 → A1 → A2; A3.1/A3.2 delivered; decisions #14–19 | Roman |
| 2026-11-25 | Added Epic F (translate on double ⌘C); decisions #37–#43; §1–§3 and risks updated | Roman |
| 2026-11-25 | Epic D fleshed out: card at the selection, starting with a probe gate; decisions #47–#49 | Roman |
| 2026-12-20 | Epic F gains Phase F3: the translation card selects and copies; decisions #54–#55; §2 and risks updated | Roman |
| 2026-12-21 | F3.4: Copy becomes an icon with hover; decision #56 | Roman |
| 2026-12-21 | Added Epic G (keyboard-layout switcher); decisions #57–#64; §1–§3, risks and current focus updated | Roman |
| 2026-12-21 | G1.1–G1.3 done: layouts, rule, probe; three G1 guardrails passed, hard cases wait for Roman; decision #65 | Roman |
| 2026-12-21 | G1 gate passed (Roman read the lists); G2.1–G2.7 built, waiting for hand checks; decisions #66–#67 | Roman |
| 2026-12-22 | Released 0.1.6: layout switcher (Epic G, off by default) and the Copy icon (F3.4); G2.2 freeze fix; Mimestream checked by hand | Roman |
| 2026-12-22 | G2.2: the switcher went quiet after a layout switched by hand (0.1.6); fixed, decision #68 | Roman |
| 2026-12-22 | Released 0.1.7: the hand-switch fix (#68) | Roman |
| 2026-12-22 | G2.8 symbol pairs and G2.9 debug log built; `-` no longer disagrees on Russian; decisions #69–#70 | Roman |
| 2026-12-22 | Released 0.1.8: symbol pairs (G2.8), debug log (G2.9), the hyphen fix | Roman |
| 2026-12-28 | G2.2: words dropped after a ⌘ shortcut on Russian (since 0.1.7) and while macOS's layout switch is stuck; fixed, decision #71 | Roman |
| 2026-12-28 | G2.10: separators between digits (`10Ж30` → `10:30`), decision #72 | Roman |
| 2026-12-28 | G2.11 word frequency and G2.12 learning from the convert key; decisions #73–#74 | Roman |
| 2026-12-28 | Released 0.1.9: dropped words fixed (#71), G2.10–G2.12 | Roman |
| 2026-12-28 | 0.1.9 works for Roman except in ChatGPT for Mac; fixed (G3.3, #75) and released as 0.1.10 | Roman |

### Status legend

🔲 Not started · 🔄 In progress · ✅ Done · ⏸️ Blocked · ❌ Cut

### Current focus

**Now on: Epic G — the G2 guardrails, by hand.** Shipped in 0.1.6 (2026-12-22), off by default, with F3.4's Copy icon. 0.1.6 goes quiet after a layout is switched by hand (Roman, same day); fixed in 0.1.7 (#68), released the same day. Then G2.8 (symbol pairs `ЭЭ` → `""`, `-Ю` → `->`, `=Ю` → `=>`, `Б-` → `<-`) and G2.9 (`switcher-debug.log`, for Roman's misses of `xnj,` → «чтоб») were built and released in 0.1.8 the same day; the journal shows `ЭЭ` and `-Ю` working. 0.1.8 still drops words now and then (Roman, 2026-12-28); two causes fixed (#71) and released in 0.1.9 (2026-12-28) with G2.10 (`10Ж30` → `10:30`), G2.11 (word frequency) and G2.12 (learning from the convert key). Roman: "все работает", except ChatGPT for Mac, fixed in 0.1.10 (#75). G2.1–G2.7 are built and running: after the freeze fix Roman ran it in `tauri dev` and reported "работает все четко" (2026-12-21). The guardrails below are still to be checked one by one (Mimestream `e`×30, Ghostty, never quiet, undo), and the Telegram focus probe (G2.4) needs the `focus in ru.keepcoder.Telegram` line from the run log. G1 passed all four guardrails (false switches 7 EN / 2 RU of 5,000, catches 98.9% / 99.1%, p99 0.32 ms off the main thread; Roman accepted the lists), so G2 builds on the macOS spell checker.

**Before that: Epic D — built; its remaining guardrails need Roman (by eye, two displays, a day with the switches on).** Epic F: its dogfood week, and the F3 guardrails (select and copy from the card) checked in the app, both Roman. The MVP validation items
below still need Roman and don't block it.

**Now on:** the MVP is code-complete. What remains is **validation, not building.**

Every build step of Epics A, B and C is done. Four things are open, and every one needs
Roman rather than an agent:

1. **A3 usefulness ratings** — two result sheets, blank rating columns. The kill criterion
   has still never been evaluated.
2. **Dogfood week** — 7 consecutive days of real use, verdict recorded here.
3. **Latency** — n=8, median 1363 ms. Two more presses completes the sample.
4. **Multi-monitor** — never confirmed on a real 2-display setup.

**Epic A is complete.** Hotkey → capture → streamed critique → Esc aborts, end to end. Two
loose ends carried forward:

1. **The A3 usefulness guardrail is still unrated** — the only guardrail in Epic A with
   nothing behind it, and the one the risk register calls fatal.
2. **Latency has 4 samples, not 10**, and one exceeded the bar. Ten presses closes it.

Note for B1.4: Esc currently works through a JS `keydown` listener because the window is
still an ordinary focusable window. Once it becomes a non-activating panel it will never be
key, Esc will land in the source app, and that listener stops firing — it must be replaced
with a global event monitor, not patched.

**Still open: the A3 usefulness guardrail.** Two prompt versions have been run and the
structure half passes 20/20, but nothing is rated, so the kill criterion has never been
evaluated. Decision #14 put that gate first precisely so it would be answered before this
much existed. It is now the only guardrail in Epic A with nothing behind it.

A1.1 was built ahead of the gate (it is a scaffold, not an investment — the kill criterion
stays executable). Nothing further in A1/A2 should be built until A3 passes.

**Needs Roman, and blocks everything else.** A3.1 (prompt) and A3.2 (harness) are done; the
gate is waiting on the corpus. Start here: `docs/corpus/README.md`.

---

## 1. Executive summary

redpen is a macOS menu-bar app for a non-native English writer who wants to *improve*, not just get corrected. Select text anywhere, hit a global hotkey, and a translucent floating callout appears with an LLM critique: what sounds off, why, and how a native speaker would phrase it. Unlike every existing tool in this space (Apple Writing Tools, WritingTools, RewriteBar, Grammarly), redpen **never touches your text** — you read the critique and retype the fix yourself, which is what builds the skill. The system prompt knows the author's L1 is Russian and hunts for calques specifically.

A second mode (Epic F) covers the opposite need, reading rather than writing: press ⌘C twice quickly on text you can't read and the same card shows a translation (English → Russian, anything else → English) with notes on idioms and false friends. It replaces the round trip through a Google Translate tab.

A third part (Epic G) is a utility with no teaching in it: a keyboard-layout switcher that fixes text typed in the wrong layout ("ghbdtn" → "привет") and converts a word or selection on a key. It replaces Caramba Switcher, whose bugs Roman cannot fix. It lives in redpen because redpen already holds the Accessibility grant, the Rust/objc2 stack and the menu-bar presence it needs.

### Positioning vs Apple Intelligence Writing Tools

As of macOS Tahoe (26.x), Apple ships system-wide Writing Tools: Proofread with per-change explanations, Rewrite (incl. a custom "describe your change" prompt), popup-near-text UX. **The mechanics of redpen are commodity — Apple gives them away for free.** redpen is justified only by what Apple structurally won't build:

1. **Opposite flow direction.** Apple's explanations justify an "apply" button; the flow ends in replaced text. redpen's flow ends in the user retyping — pedagogy over output. Apple will never ship a deliberately "inconvenient" tool.
2. **Naturalness, not correctness.** Proofread targets errors; grammatically-correct-but-non-native phrasing ("I have a possibility to…") passes clean. Rewrite fixes it silently, without the *why*. The L1-aware critique lives exactly in that gap.
3. **Memory.** Apple explains a change once and forgets. The error journal (Epic E) — "14th article miss this month" — is the moat; Apple optimizes output quality for a billion users, not pedagogy for language learners.
4. **Control.** Own model, own prompt, own L1 context.

Consequence for priorities: the panel (Epics B–C) carries no defensible value by itself; critique quality (A3 gate) and the journal (Epic E) carry all of it.

---

## 2. Technical decisions

| Area | Decision | Rationale |
|------|----------|-----------|
| Shell | Tauri v2 (Rust + system WKWebView) | UI is the differentiator; iterating a translucent card is faster in CSS than SwiftUI. Native surface is small and fully covered by plugins |
| Text capture | Simulated ⌘C via `enigo` + pasteboard snapshot/restore | Works everywhere ⌘C works, incl. Electron. AX-based capture is patchy exactly in the apps that matter (Slack, browsers). Technique proven by WritingTools |
| Floating panel | `tauri-nspanel`, **pinned to a commit** | Only way to get a non-activating NSPanel in Tauri. Git-branch dependency → pin. Both focus-stealing paths must be disabled: `canBecomeKeyWindow` override AND the nonactivating style mask |
| LLM | Anthropic Messages API only, SSE streaming, configurable `base_url` | One provider keeps v1 small; custom base_url gives proxies/compatible endpoints for free. Multi-provider is explicitly out of scope for v1 |
| Config | Strict JSON at `~/Library/Application Support/redpen/config.json`, hot-reloaded; the system prompt is a Markdown file compiled into the app, overridable by `system_prompt_path` (#53) | The system prompt gets edited dozens of times a day during tuning; an editor beats any settings UI — and an escaped 141-line JSON string would beat neither. Annotated copy: `config.example.jsonc`, parsed by nothing |
| Response contract | Markdown critique + trailing ```json block with error tags | Journal (Epic E) needs structured tags from day one even though the journal ships later. Tags at the *end* so the user reads prose, not streaming JSON |
| Core principle | **Never insert, replace, or paste anything** — in the critique and the translation | The entire thesis. The one exception is the layout switcher (Epic G, #58), which re-enters keys the user just typed in the wrong layout and never changes wording |
| Translation trigger | Double ⌘C (≤ ~400 ms), seen by a passive global NSEvent key monitor; the pasteboard is read, not written | Never consumes ⌘C and needs no permission beyond Accessibility. The target app has already copied, so no synthetic ⌘C and no restore. Decision #38 |
| Copy from the translation card | Translation text selects; ⌘C is grabbed as a hotkey only while the card is up with a selection; a Copy button takes the translation without its notes. The critique card stays unselectable | The panel is never key, so a plain ⌘C would reach the app underneath. redpen writes the pasteboard only on an explicit copy, and still never pastes. Decisions #54, #55 |
| Layout switcher | Active `CGEventTap` inside redpen on its own thread; fixes by switching the layout and replaying the same keycodes; acts only in editable text fields; detector v1 is macOS's `NSSpellChecker` both ways, no bundled data | Decisions #59–#63. The tap is the only way to hold the user's next keys while a fix is typed; the spell checker needs no shipped dictionaries. G1 gates the detector before anything sits in the keystroke path |
| Translation model | `translate_model` (default `claude-sonnet-5`), `translate_effort` `low`, prompt compiled in | Must beat a browser tab on speed; low effort is the lever, not a smaller model. Decisions #43, #44 |
| Caret positioning | Epic D: AX selection rect → field frame → mouse, in `anchor.rs` on `objc2-application-services`; apps asked to build their tree on activation | Measured per app by `scripts/ax-probe.swift` (D1). Decisions #48–#52 | Raw AX C API from Rust is ~120 lines of unsafe FFI; a `@_cdecl` Swift function is 15 lines. Panel positions at the mouse cursor until then |
| Model | `claude-sonnet-5`, adaptive thinking, `output_config.effort: "medium"` | Decision #25 (supersedes #15). Effort — not model tier — is the latency lever; thinking is on by default and renders as a blank card until it finishes (decision #16). This tier does not accept `fallbacks` (decision #24) |
| Tag vocabulary | Fixed 20-tag list, embedded in the prompt itself | Epic E cannot aggregate freeform tags. The harness extracts the list from the prompt and validates every response against it, so there is one source of truth |
| License hygiene | Read WritingTools for techniques; copy zero lines | WritingTools is GPL-3.0; repo visibility here is undecided, so keep the codebase unencumbered |

---

## 3. Architecture overview

```
        global hotkey (tauri-plugin-global-shortcut)
                          │
                          ▼
  ┌─────────────────────────────────────────────┐
  │ capture.rs                                  │
  │ pasteboard snapshot → ⌘C via enigo →        │
  │ poll changeCount (5ms, 2s timeout) →        │
  │ read text → restore snapshot*               │
  └───────────────┬─────────────────────────────┘
                  │ selected text
                  ▼
  ┌──────────────────────────┐   config.json (hot-reloaded)
  │ llm.rs                   │◀── api_key · base_url · model
  │ POST /v1/messages        │    system_prompt
  │ stream: true (SSE)       │
  └───────────────┬──────────┘
                  │ text deltas (Tauri events)
                  ▼
  ┌──────────────────────────┐
  │ panel (NSPanel via       │
  │ tauri-nspanel), webview  │
  │ renders streaming        │
  │ markdown; Esc closes     │
  └──────────────────────────┘

  * restore is skipped if a third party changed the
    pasteboard while we held it (clipboard-manager truce)
```

Hotkey fires → text is captured through the pasteboard → streamed to Anthropic → deltas render live in a non-activating translucent panel near the mouse. Focus never leaves the app the user is typing in.

Second entry point (Epic F): a passive key monitor sees ⌘C twice within ~400 ms → reads the text the target app just put on the pasteboard (no synthetic ⌘C, no restore) → `llm.rs` with the translate prompt and model → the same panel, rendered in translate mode.

Third (Epic G): an active `CGEventTap` on its own thread buffers keycodes per word → at a word boundary, the keys rendered in both layouts (`UCKeyTranslate`) go through the detector (`NSSpellChecker` both ways) → a wrong layout is fixed inside the callback: switch the input source, Backspaces, the same keycodes replayed at the session tap. An Accessibility check of the focused element, cached off the tap thread, keeps it out of anything that is not a text field. A watchdog keeps the tap alive; the tray shows its state.

---

## 4. Epics

### Epic A — Core pipeline, ugly on purpose · MVP

**Goal:** hotkey → captured selection → streamed critique in an unstyled window, end to end.
**Success metrics:** capture works in the 5 daily-driver apps; first token < 1.5 s (p50); prompt validated on real texts (gate A3).

**Build order: A3 → A1 → A2.** Phase numbering is kept as-is for history; the order is not the
numbering. A3 is the gate with the kill criterion, and it becomes unexecutable the moment A1
and A2 exist — nobody kills a project after spending weekends on the plumbing. A3 depends on
neither. See decision #14.

#### Phase A3 — Prompt validation gate · **runs first**

Nothing here depends on A1 or A2: corpus evaluation is offline text-in, text-out, driven by
`evals/run.sh` (bash + curl, no Rust toolchain). Decision #14.

| Step | Description | Status | Notes |
|------|-------------|--------|-------|
| A3.1 | Draft system prompt v1 (L1-aware critique + variants + tags) | ✅ | `prompts/critique.md` |
| A3.2 | Eval harness: prompt variant × corpus → rating sheet | ✅ | `evals/run.sh` |
| A3.3 | Corpus: 20 real recent texts by Roman | ✅ | 20 texts, verbatim, gitignored |
| A3.4 | Iterate prompt against corpus; record verdicts | 🔄 | v1 + v2 run (2 of 3); **needs Roman's ratings** |

**Steps (detail):**

- **A3.1 — Prompt.** Deliverable: `prompts/critique.md` (copied into config default). Contract: author's L1 is Russian — hunt calques (articles, prepositions, "possibility to", tense aspect), tone register; output = short verdict → per-fragment critique with natural rewrites → closing ```json block: `{"tags": ["article-missing", ...]}`. The prompt carries two constraints the app cannot enforce for it: **never emit a whole-text rewrite** (decision #18) and **tags come from a fixed vocabulary** (decision #17).
- **A3.2 — Harness.** Deliverable: `evals/run.sh` — runs one prompt variant across the corpus at a given effort, machine-checks every tag block (parses? all tags in vocabulary? response truncated?), and writes `docs/corpus/results-<variant>-<effort>.md` with the rubric and blank rating columns. Resolves `api_key`/`base_url`/`model` from the app's own `config.json`, so it exercises the A2.1 config contract before `config.rs` exists. Outlives the gate as the regression suite for every later prompt edit.
- **A3.3 — Corpus.** Deliverable: `docs/corpus/` with 20 real texts (Slack messages, emails, post drafts). Roman supplies these; an agent must not invent them — synthetic texts contain the errors a model already knows how to find, so the gate would pass while telling you nothing. Mix and rationale in `docs/corpus/README.md`.
- **A3.4 — Iterate.** Deliverable: filled rating column in `docs/corpus/results-*.md`. Read the rubric in the generated sheet *before* the first output — one rater across three iterations will otherwise drift, and downward, exactly when the kill criterion needs a stable standard.

**Exit guardrails — Phase A3 → A1**

| Guardrail | Criteria (pass/fail) | Status | Actual outcome |
|-----------|----------------------|--------|----------------|
| Usefulness | ≥ 15/20 corpus outputs rated "useful" **or "correctly-silent"** by Roman | 🔲 | |
| Structure | ```json block parses **and every tag is in vocabulary** in 20/20 outputs | ✅ | **20/20 and 20/20**, `claude-sonnet-5` @ effort `medium`, 2026-08-26. Caveat: 2/20 outputs flagged a fragment without emitting a tag for it, so the issue never reaches the Epic E counts — surfaced as `⚠️ untagged` in the results table, to fix in the next prompt iteration |
| Misteaching | ≤ 2 outputs contain a "wrong item" (diagnostic; recorded per output) | 🔲 | |
| **Kill criterion** | If < 10/20 after 3 prompt iterations: stop, rethink the product before building any UI | 🔲 | |

`correctly-silent` was added after the corpus landed: roughly a quarter of real messages
("Feeling sick, taking off today") have nothing wrong with them, and a prompt that stays quiet
on those is behaving correctly — but under a useful/water/wrong rubric that correct behaviour
scores as a miss, so a perfect prompt could fail the gate. Decision #22.

---

#### Phase A1 — Scaffold, hotkey, capture

| Step | Description | Status | Notes |
|------|-------------|--------|-------|
| A1.1 | Tauri v2 scaffold; main window `"visible": false` in config | ✅ | accessory activation policy + tray icon |
| A1.2 | Global hotkey registration + menu-bar tray icon (quit, open config) | ✅ | verified by hand: 11 hotkey fires, both menu items |
| A1.3 | `capture.rs`: snapshot → ⌘C → poll → read → restore | ✅ | 7 unit tests; verified by hand incl. clipboard restore |
| A1.4 | Manual capture test checklist executed | ✅ | `docs/manual-tests.md` filled in — all green |

**Steps (detail):**

- **A1.1 — Scaffold.** ✅ Deliverable met: `npm run tauri dev` boots an app with a hidden window and a menu-bar tray icon. Window is created hidden so it can later be converted to a panel *before* first show. Also set here: `ActivationPolicy::Accessory`, so there is no Dock icon, no app menu, and the process never becomes the active application — the premise Epic B rests on. Frontend is Vite + vanilla TS (HMR for the C1 card iteration, no framework weight in a HUD). Tray art was the stock Tauri icon; the menu-bar template image landed in C1.5.
- **A1.2 — Hotkey + tray.** ✅ Deliverable met: `⌥⌘E` (from config, `"Alt+Cmd+E"`) fires a Rust handler that logs; tray menu has Quit and Open Config, which opens the JSON in the default editor. Brings in a minimal `config.rs` — `load()` and `ensure_exists()` only, reading the exact file `evals/run.sh` already writes. **No watcher and no hot reload: that is still A2.1.** `ensure_exists()` is borrowed from A2.1 because Open Config needs a file to open on a clean machine; it writes mode 600.
- **A1.3 — Capture module.** ✅ Deliverable met: `capture::selection() -> Result<String, CaptureError>` plus 7 unit tests against a mocked pasteboard, one per battle-scar. The algorithm lives in `capture_with()` with the clipboard, keystroke and all three timings injected, so the scars are testable without a real pasteboard or a 2s wait. Capture runs on its own thread — blocking the hotkey handler for a 2s secure-input timeout would stall the UI and swallow the next press. Release builds log a character count only, never the user's text.
  ```rust
  pub fn selection() -> Result<String, CaptureError> {
      let snapshot = Pasteboard::snapshot();          // all types, not just text
      let before = Pasteboard::change_count();
      Enigo::new().key_sequence_cmd('c');             // CGEvent under the hood
      sleep(Duration::from_millis(50));               // min settle delay
      let text = poll_change(before, Duration::from_millis(5), Duration::from_secs(2))?;
      if Pasteboard::change_count() == before + 1 {   // nobody else touched it
          snapshot.restore();
      }                                               // else: leave it alone
      Ok(text)
  }
  ```
  Battle-scars to preserve (learned from WritingTools, reimplemented): the 50 ms settle delay, changeCount comparison instead of content comparison, and *skipping* restore when an external app (clipboard manager) altered the board mid-flight.
- **A1.4 — Manual checklist.** Deliverable: `docs/manual-tests.md` with a capture matrix, filled in. This code is untestable in CI; the checklist is the test artifact.

**Exit guardrails — Phase A1 → A2**

| Guardrail | Criteria (pass/fail) | Status | Actual outcome |
|-----------|----------------------|--------|----------------|
| Capture matrix | Selection captured in Slack, Chrome (GitHub textarea), Telegram, Mail.app, VS Code | ✅ | **5/5**, reported by Roman 2026-08-26 |
| Clipboard integrity | Prior clipboard contents (incl. an image) restored after capture; no fight with Raycast/Maccy clipboard history | ✅ | **pass** for text, image and RTF. An image seeds 9 pasteboard types; all are snapshotted and restored |
| Secure input | In a password field (secure input on): clean timeout error within 2 s, no hang, no crash | ✅ | **pass** — clean timeout, no hang. Capture runs off the hotkey thread, so the UI stays responsive |

#### Phase A2 — LLM pipeline into an unstyled window

| Step | Description | Status | Notes |
|------|-------------|--------|-------|
| A2.1 | Config loader with hot reload (fs watch) | ✅ | 8 unit tests; reload driven end-to-end |
| A2.2 | `llm.rs`: SSE client streaming deltas as Tauri events | ✅ | 12 parser tests; verified live end-to-end |
| A2.3 | Webview renders the markdown stream; Esc closes + aborts | ✅ | abort proven: no `critique done` after Esc |

**Steps (detail):**

- **A2.1 — Config.** ✅ Deliverable met. `ConfigStore` holds `Loaded { config, system_prompt }` behind an `Arc<RwLock<_>>`; `config::watch` reloads both files live. Two implementation notes worth keeping: it watches the **directories**, not the files, because editors save by writing a temp file and renaming it over the target — a watch on the file follows the old inode and goes silent after the first save. And change detection compares **content**, not events: one save fires several fs events, so the cheap re-read plus a diff is simpler than debouncing and cannot miss a change the way a time window can. Rebinding the hotkey live is the visible proof. A malformed config degrades to defaults and logs, rather than stopping a running app.
- **A2.2 — SSE client.** Deliverable: `llm::critique(text, config)` posting to `{base_url}/v1/messages` with `stream: true`, the prompt in the **`system` field** (never concatenated into the user message), emitting `content_block_delta` texts as `critique-delta` events; request holds an `AbortHandle`.
- **A2.3 — Render.** Deliverable: plain window (not yet a panel) that opens on hotkey, streams markdown, closes on Esc, and aborts the in-flight request on close — no token burn after dismissal.

**Exit guardrails — Phase A2 → Epic B**

| Guardrail | Criteria (pass/fail) | Status | Actual outcome |
|-----------|----------------------|--------|----------------|
| Latency | First visible token < 1.5 s p50 over 10 runs | 🔄 | **n=8: 1199, 1215, 1336, 1357, 1369, 1452, 1614, 4058 ms** (sonnet-5, effort medium). Median **1363 ms**, under the bar; 2/8 exceeded 1500 ms and the 4058 ms outlier was a first call after a rebuild (cold connection). Two more runs completes the sample. Effort is the lever if it fails (decision #16) |
| Abort | Esc mid-stream → request cancelled (verified in logs), window closes | ✅ | 2026-08-26: `first token in 1215 ms` → `dismissed — request aborted`, **with no `critique done` line following** — the stream really was killed, not just hidden |
| Config loop | Edit system_prompt in editor → next invocation uses it, no restart | ✅ | Reload verified 2026-08-26 (prompt edit → `prompt reloaded`, no restart; identical content correctly produced **no** reload; hotkey rebound live; malformed JSON logged and the app stayed up). `llm.rs` reads `system_prompt` from the store per invocation, so the next press uses the edited prompt |

---

### Epic B — The panel · MVP

**Goal:** the unstyled window becomes a non-activating floating NSPanel that never steals focus from the app being typed in.
**Success metrics:** user can keep typing in the source app while the panel is visible; zero focus flicker.

#### Phase B1 — NSPanel conversion

| Step | Description | Status | Notes |
|------|-------------|--------|-------|
| B1.1 | Pin `tauri-nspanel` to a commit; convert window pre-show | ✅ | pinned to `c9ec213`; converted while hidden |
| B1.2 | Disable both focus paths; floating level; all-spaces behavior | ✅ | verified: focus stays in Slack |
| B1.3 | Position at mouse; clamp to screen; multi-monitor coords | ✅ | all maths stays in AppKit coords — decision #29 |
| B1.4 | Dismissal: Esc, click-outside, auto-hide on app switch | ✅ | global NSEvent monitors — decision #30; Esc grabbed as a hotkey while visible — decision #36 |

**Steps (detail):**

- **B1.1 — Conversion.** Deliverable: hidden window converted to NSPanel at startup, before first show. Conversion after show = one frame of focus theft.
- **B1.2 — Focus discipline.** Deliverable: panel with `canBecomeKeyWindow = false` **and** `NSWindowStyleMaskNonactivatingPanel`. These kill two *different* activation paths; both are required. Level `.floating`, visible over full-screen apps (collection behavior).
- **B1.3 — Positioning.** Deliverable: panel appears at the mouse cursor, clamped to the current screen's visible frame. AX top-left vs AppKit bottom-left coordinate conversion handled per-screen (classic two-monitor "panel off-screen" bug).
- **B1.4 — Dismissal.** Deliverable: since the panel never becomes key, Esc lands in the *source app* — so dismissal uses a local+global event monitor for Esc, click-outside detection, and hide on frontmost-app change. This is the subtle step of the epic; budget time for it.

**Exit guardrails — Phase B1 → Epic C**

| Guardrail | Criteria (pass/fail) | Status | Actual outcome |
|-----------|----------------------|--------|----------------|
| No focus theft | Invoke while typing in Slack: caret stays, typing continues uninterrupted, menu bar still shows Slack | ✅ | **pass**, reported by Roman 2026-08-26 — "focus stays in slack" |
| Dismissal | Esc / click-outside / ⌘Tab all hide the panel; stream aborted | ✅ | **pass** — 4 dismissals logged, every one `dismissed — request aborted`, including one mid-stream (first token 1336 ms, no `critique done` after) |
| Multi-monitor | Correct position on a 2-display setup with different resolutions | 🔄 | Covered by Roman's "all works", but **not separately confirmed** and vacuous if only one display was attached. Re-check on a real 2-display setup before trusting it |

---

### Epic C — Polish · MVP

**Goal:** the panel is something you *want* to summon: translucent, typographically clean, instant-feeling.
**Success metrics:** hotkey → panel visible < 300 ms; Roman uses it daily for a full week without irritation.

#### Phase C1 — Look and feel

| Step | Description | Status | Notes |
|------|-------------|--------|-------|
| C1.1 | Vibrancy/translucency (window-vibrancy crate), card design | ✅ | direction chosen by Roman: inline annotation + adaptive vibrancy |
| C1.2 | Streaming render polish: highlight fragments, variants layout | ✅ | tag block split in Rust; 6 tests. Fragment/variant *layout* belongs to C1.1 |
| C1.3 | Panel pre-warm: keep created+hidden, show instantly | ✅ | **3 ms** hotkey → visible |
| C1.4 | Accessibility-permission onboarding flow | ✅ | implemented; **onboarding screen itself never seen** — permission was already granted |
| C1.5 | App icon + menu-bar template image | ✅ | replaces the stock Tauri art on both surfaces; `scripts/build-icons.sh` regenerates from SVG |

**Steps (detail):**

- **C1.1 — Card.** ✅ Borderless translucent card, `NSVisualEffectMaterial::Popover` so it follows the system light/dark appearance. Roman chose the direction: **inline annotation** for the fragment/rewrite pairing, **adaptive vibrancy** for the treatment.
  **Layout is chosen per fragment, not globally.** Measured against the corpus, 46% of rewrites change ≤2 words (inline is ideal), 33% change 3–4, and 21% restructure the sentence entirely — where an inline marker would highlight most of the line and explain nothing. So a word-level edit span picks inline or stacked per note. Two smaller calls: the card sets `user-select: none`, since a rewrite you can copy quietly undoes decision #1; and the mark is crimson `#b03a4a` against green `#0a7c3e` for the rewrite. *(This step originally called for amber over red, on the grounds that half of what redpen flags is grammatically correct English. That never reached code — the CSS has been crimson since the card was first built. Settled in favour of the shipped colour by decision #33.)* *(The inline/stacked split is superseded by decision #35: every note is now one merged line, and only an unrelated rewrite stays stacked.)*
- **C1.2 — Render.** Deliverable: the trailing ```json block is detected and stripped from the rendered stream (parsed silently for Epic E); user only ever sees prose.
- **C1.3 — Pre-warm.** Deliverable: webview stays alive hidden; show is repositioning + unhide, no cold WKWebView start on the hot path.
- **C1.4 — Onboarding.** Deliverable: first-run screen prompting Accessibility permission (`AXIsProcessTrustedWithOptions`) with a note that macOS requires re-granting after app updates.
- **C1.5 — Icon.** ✅ Deliverable: no stock Tauri art left in the build. **Two pieces, not one** — see decision #33. The bundle icon (`design/appicon.svg`) is the margin mark: a paragraph with one word struck in crimson and the fix hanging off the elbow, i.e. the card itself as a picture, and only the changed word is marked, per C1.2. The tile is a true superellipse `|x/412|^5 + |y/412|^5 = 1` at 824px on a 1024 canvas — both numbers measured off a real macOS system icon, matching Apple's silhouette to a 0.34px mean deviation at 256px, since Tauri's `icon` command applies no mask of its own.
  The menu-bar glyph (`design/tray-template.svg`) is a separate drawing, because a template image is pure black plus alpha and none of the colour survives. There the struck word becomes two thin bars whose gap *is* the pen stroke, with the correction solid and indented below. It is authored at 38×36 px on a whole-pixel grid: `tray-icon` forces the NSImage to 18pt tall, so that is an exact 2× on retina, and half-pixel coordinates render as grey mush at this size.
  Detail is aimed at 128px and up, where a Finder icon actually lives; below 64px it resolves to warm paper with a red and a green mark. Nothing is legible at 16px — no Mac icon is — and the job there is a distinctive colour and silhouette.

**Exit guardrails — Phase C1 → MVP done**

| Guardrail | Criteria (pass/fail) | Status | Actual outcome |
|-----------|----------------------|--------|----------------|
| Speed | Hotkey → visible panel < 300 ms | ✅ | **3 ms** (n=1, but a 100× margin). The webview is created hidden at startup and never torn down, so showing is a reposition plus `orderFrontRegardless` — no cold WKWebView on the hot path |
| Dogfood week | 7 consecutive days of real use; Roman's verdict recorded here | 🔲 | |

---

### Epic D — Card at the selection · Next

**Goal:** the card appears next to the text you selected, not wherever the mouse happens to be. With the keyboard-only flow (select with ⇧-arrows, press ⌥⌘E or ⌘C ⌘C) the mouse is often across the screen, and the card lands far from what it is about.
**Success metrics:** in each daily app where macOS reports where the selection is, the card sits beside it; everywhere else it falls back to the mouse exactly as today; hotkey → visible stays under 300 ms.

Applies to both triggers, the critique (⌥⌘E) and the translation (⌘C ⌘C). Decision #47.

**Probe first** (decision #48). Whether this is worth building depends entirely on what each app reports through Accessibility, which nobody can predict: native AppKit text views report the exact rectangle of a selection, Chromium and Electron often report nothing or garbage, and some report only the frame of the whole text field. Phase D1 measures that in Roman's own apps before any app code changes.

#### Phase D1 — Probe

| Step | Description | Status | Notes |
|------|-------------|--------|-------|
| D1.1 | `scripts/ax-probe.swift`: what the focused element reports about its selection, and how fast | ✅ | adds a focus tree-walk fallback and treats a zero rect as no answer — both needed for Electron |
| D1.2 | Run it in the daily apps, scripted where possible; fill the table below | ✅ | 5 apps scripted 2026-11-25. Telegram, Mail, PhpStorm, Ghostty need Roman: drafts sync, or it is Claude's own terminal. **No rect has been seen drawn yet** — Ghostty has no Screen Recording |

**Steps (detail):**

- **D1.1 — Probe.** Deliverable: a Swift command-line tool (compiled with `swiftc`, no app code touched) that, for the frontmost app, prints:
  - the focused element's role (`AXFocusedUIElement` of the system-wide element, then of the app);
  - `AXSelectedTextRange` and `AXSelectedText`, to confirm it is looking at the right selection;
  - `AXBoundsForRange` for that range (parameterized attribute), converted to AppKit coordinates;
  - the element's own frame (`AXPosition` + `AXSize`) as the second tier;
  - the mouse position, so each tier can be compared against the fallback;
  - how long each call took, with `AXUIElementSetMessagingTimeout` at 200 ms.

  For Chromium and Electron it also tries again after setting `AXManualAccessibility` (Electron) or `AXEnhancedUserInterface` (Chrome) to true on the app element. Both are known switches that make those apps build their accessibility tree on demand. The probe records whether that changes the answer, and what it costs.
  **Coordinates:** AX answers in top-left, y-down screen space; AppKit (and `panel.rs`) uses bottom-left, y-up. The flip uses the **primary** screen's height, never the screen the rect is on (decision #29).
- **D1.2 — Matrix.** Deliverable: the table below, one row per app, with a selection made in the place Roman actually writes or reads. Correctness is judged by drawing the reported rectangle on screen (a borderless debug window), not by eyeballing numbers.

| App | Where | Selection rect | Field frame | Fix needed | Time | Usable tier |
|-----|-------|----------------|-------------|------------|------|-------------|
| TextEdit | document | ✅ 95×14, the selected words | ✅ | — | 0 ms | selection |
| Mail | draft body | | | | | |
| Safari | page text / textarea | ✅ both (page via text markers) | ✅ | — | 0–9 ms | selection |
| Chrome | page text / textarea | ✅ both (page via text markers) | ✅ | **yes**: no focused element at all until the switch, then ~1–2 s to build the tree | 0 ms | selection, with the switch |
| Slack | message box | ❌ zero rect | ✅ the message box, 1119×35 | **yes**, same as Chrome | 0 ms | field |
| Telegram | (first try, place unrecorded) | ❌ none | ❌ no focused element; a 49-node tree walk found nothing focused | not Electron | 10 ms | mouse (run by Roman) |
| VS Code | editor | ❌ zero rect | ⚠️ a 0-wide, 18 pt hidden input that Monaco keeps **at the caret** | **yes**, then ~2 s | 0–13 ms | caret, via the field frame |
| PhpStorm | editor | | | | | |
| Ghostty | terminal text | ❌ none | ⚠️ the whole terminal area, 1078×713 — no use as an anchor | switches unsupported | 0 ms | mouse (run by Roman) |

Findings that shape D2 regardless of the rest: the Electron/Chromium switch (`AXManualAccessibility`) has to be set **ahead of time** (when the app activates), not at the hotkey, because the app needs 1–2 s to build its tree; and Chrome's own `AXEnhancedUserInterface` answered "not implemented" yet the tree appeared anyway. Selecting a *received* message in Slack (reading, not writing) is untested. A field frame taller than ~200 pt or close to the window's own size (Ghostty) says nothing about where the text is, so D2 treats it as no answer and keeps the mouse.

**Exit guardrails — Phase D1 → D2**

| Guardrail | Criteria (pass/fail) | Status | Actual outcome |
|-----------|----------------------|--------|----------------|
| Worth building | The selection rect or the field frame is correct in at least half the daily apps, **including at least two of Slack, Chrome, VS Code** (where Roman spends the day). Otherwise Epic D is parked with the matrix recorded, and the decision logged | ✅ | 5 of 7 measured apps give an anchor (TextEdit, Safari, Chrome: the selection; Slack: the message box; VS Code: the caret), all three of Slack/Chrome/VS Code among them. Ghostty and Telegram give nothing; Mail and PhpStorm unmeasured. **Plausible, not seen**: no rect was checked drawn on screen — D2's "beside the selection" guardrail is where that happens. Decision #50 |
| Fast enough | Every usable tier answers in < 50 ms p95; a slower app is treated as "falls back to the mouse" | ✅ | 0–13 ms everywhere, the tree walk included (single samples per app, not a p95) |
| Switches are safe | If `AXManualAccessibility` / `AXEnhancedUserInterface` is needed, it causes no visible side effect in that app (window animation, lag) over a day of use; otherwise it is not used | ⏸️ | needed for Chrome, Slack, VS Code; can only be judged in daily use, so it moves to D2's exit guardrails |

#### Phase D2 — Position at the selection

Shape depends on D1, so these steps are deliberately lighter.

| Step | Description | Status | Notes |
|------|-------------|--------|-------|
| D2.1 | AX lookup in the app: tiers from D1, 50 ms budget, off the main thread | ✅ | `anchor.rs` on `objc2-application-services`, not a Swift shim (#51); answers in 0–13 ms |
| D2.2 | `panel::position_at_rect`: below the selection, flip above, clamp | ✅ | `anchor::place` (pure, 10 tests) + `panel::position_at` |
| D2.3 | Both triggers use it; mouse stays the fallback | ✅ | the Electron/Chromium switch is set as each app activates (#52); each lookup is logged as `anchor: …` |

**Steps (detail):**

- **D2.1 — Lookup.** Deliverable: `selection_rect() -> Option<Rect>` returning the best tier D1 proved usable, `None` otherwise. Swift shim via `swift-rs` as decision #9 planned, **unless** D1 shows the needed calls are few enough to write directly against the `objc2` crates already in the tree. D1 settles that, and the choice gets a decision row. A hard budget of 50 ms (messaging timeout plus a deadline), because the card currently shows in 3 ms and the guardrail is 300 ms.
- **D2.2 — Placement.** Deliverable: `panel::position_at_rect(rect)`. The card's top-left goes 8 pt below the selection's bottom-left. If there is no room below on that screen, it flips above. Then it clamps to `visibleFrame` like `position_at_mouse`. Unit-tested as a pure function of (rect, card size, visible frame), including a selection on a secondary display with negative coordinates.
- **D2.3 — Wiring.** Deliverable: ⌥⌘E and ⌘C ⌘C both ask for the rect first and fall back to `position_at_mouse`. For ⌥⌘E the lookup has to happen **before** the panel shows (the show can move focus for a frame, the first-press bug), within the 50 ms budget.

**Exit guardrails — Phase D2 → Epic D done**

| Guardrail | Criteria (pass/fail) | Status | Actual outcome |
|-----------|----------------------|--------|----------------|
| Beside the selection | In every app D1 marked usable, the card appears next to the selection, 10 tries each | 🔄 | 2026-11-25, one scripted try per app, checked by the card's frame against the reported rect: TextEdit, Safari and Chrome 8 pt under the selected words, left edges aligned; VS Code 8 pt under the caret line; Slack flipped above the message box (no room below). Not 10 tries, and not yet seen by eye |
| Never worse | In every other app it appears at the mouse as before; never off-screen, never over the selected text | 🔲 | |
| Two displays | Selection on the secondary display → card on that display (the classic flip bug, decision #29) | 🔲 | |
| Speed | Hotkey → visible panel still < 300 ms | ✅ | panel visible 0–4 ms after the lookup, which itself took 0–13 ms |
| Switches are safe | Carried from D1: with `AXManualAccessibility` set on Chrome, Slack and VS Code, a day of use shows no lag or odd window behaviour (Roman) | 🔲 | |

---

### Epic E — Error journal · Post-MVP (v2)

**Goal:** the app's long-term moat — accumulate the ```json error tags per critique and surface recurring weaknesses ("14 article misses before abstract nouns this month").
**Success metric:** weekly digest that changes what Roman practices.

Rough plan: append tags + timestamp to a local store (SQLite via `rusqlite`, or JSONL if that's overkill); a "weekly digest" entry point (tray menu) that aggregates counts, trends, and asks the LLM for one targeted exercise. No cloud, no accounts — local only. Design deliberately deferred; the only v1 obligation is the response contract already in place (decision #6).

---

### Epic F — Translate on double ⌘C · Next

**Goal:** replace the Google Translate tab. Select text you can't read in any app, press ⌘C twice quickly, and the card shows a translation, with short notes where a literal reading would mislead. You never leave the app you're in.
**Success metrics:** double ⌘C → first translated token < 1 s (p50); zero false triggers across a day of ordinary copying; Roman stops opening the Google Translate tab.

**Behaviour (agreed with Roman 2026-11-25):**

- **Trigger:** two ⌘C presses within ~400 ms. A single ⌘C stays an ordinary copy and redpen ignores it.
- **Direction is automatic, with no setting:** English → Russian; any other language (Russian, Dutch, anything) → English. Decision #39.
- **Output:** the translation, then notes only where there is something to explain: an idiom, a false friend, a place where the literal reading misleads. Plain text gets no notes. Notes are in Russian whatever the direction. Decisions #41, #42.
- **Same card as the critique:** non-activating, at the mouse; Esc or a click outside dismisses it and aborts the request.
- **Clipboard untouched:** the copy was the user's own, so there is nothing to restore.
- **Nothing selected** (no copy lands after the second press): no card at all. A double ⌘C can be an accident, and an error card there is noise.
- **Card already open:** its content is replaced and the request in flight is aborted.

#### Phase F1 — Trigger and pipeline

| Step | Description | Status | Notes |
|------|-------------|--------|-------|
| F1.1 | `doublecopy.rs`: pure double-press detector, injected clock, unit tests | ✅ | 14 tests; triple press fires once, suppression forgets the pending press |
| F1.2 | Passive global key monitor → detector → read the pasteboard after the second press | ✅ | 5 tests for the read; logs only. Checked 2026-11-25 in TextEdit via System Events: double fires, single doesn't, nothing selected stays silent, ⌥⌘E doesn't trigger |
| F1.3 | `llm.rs` takes prompt, model and effort as parameters; critique path unchanged | ✅ | `llm::Request`; translation skips the tag splitter entirely. Haiku 5.5 verified live: adaptive thinking + effort `low` accepted, 0.6 s. Critique re-checked end to end |
| F1.4 | `prompts/translate.md` bundled via `include_str!`; `translate_*` config fields | ✅ | wired to the card; live in the app: first token 645–852 ms. Default model switched to Sonnet 5 / `low` after sampling (#44). Known miss: a prompt-injection line gets a note about the task itself |
| F1.5 | Translate fixtures (en / ru / nl) run through the harness | ✅ | `evals/translate.sh`, a sibling of `run.sh`; Sonnet 5 / `low` 36/36 over 3 runs |

**Steps (detail):**

- **F1.1 — Detector.** Deliverable: a pure `DoubleCopy` with `press(at: Instant) -> bool` and a suppression flag, plus `is_plain_cmd_c(keycode, flags, is_repeat)`, both unit-tested the way `capture_with` is: no real keyboard, no wall clock. Tests: two presses inside the window fire; two outside don't; a third press right after a fire does not fire again (a triple press is one translation); presses while suppressed are ignored; Shift/Option/Control or auto-repeat don't qualify.
  ```rust
  pub struct DoubleCopy { window: Duration, last: Option<Instant>, suppressed: bool }
  impl DoubleCopy {
      pub fn press(&mut self, at: Instant) -> bool {
          if self.suppressed { self.last = None; return false; }
          match self.last.take() {
              Some(prev) if at.duration_since(prev) <= self.window => true, // `last` stays None
              _ => { self.last = Some(at); false }
          }
      }
  }
  ```
- **F1.2 — Monitor.** Deliverable: `NSEvent::addGlobalMonitorForEventsMatchingMask_handler(KeyDown)` installed at setup next to `panel::install_dismissal`. It is the same mechanism as decision #30: it observes and never consumes, so ⌘C keeps working everywhere, and it needs nothing beyond the Accessibility grant redpen already has. The keycode is `kVK_ANSI_C` (0x08), never a character, so a Russian layout still matches (decision #27). Record the pasteboard `changeCount` at the first press. On a fire, off the main thread, wait ≤ ~300 ms for it to move past that baseline, then read the text; no change, not text, or whitespace means stay silent. **The detector is suppressed while a ⌥⌘E capture runs:** capture sends synthetic ⌘C on the same keycode, up to twice, and a global monitor cannot tell those from the user's. Suppression outlasts the capture by 250 ms, because the monitor receives key events asynchronously. F1.2 stops at logging the captured text; putting it on the card is F1.4.
- **F1.3 — LLM parameters.** Deliverable: `build_body` / `run` take the system prompt, model and effort from the caller instead of reading the critique's fields; the critique passes exactly what it does today, and the existing parser tests pass untouched. Thinking stays adaptive for both modes (decision #16). Translation output has no trailing ```json block, and the tag splitter passes it through unchanged; a test proves that. **Verify against the live API** that the translate model accepts `output_config.effort` and adaptive thinking; if a tier rejects either, gate it per model the way `fallbacks` is (decision #24).
- **F1.4 — Prompt and config.** Deliverable: `prompts/translate.md`, compiled in with `include_str!` so translation works with zero setup. `translate_prompt_path`, if set, overrides it and hot-reloads like the critique prompt. New optional config fields: `translate_model` (default `claude-sonnet-5`, see #44), `translate_effort` (default `low`), `translate_prompt_path` (default empty → bundled). Documented in `config.example.jsonc` and the README table. This step also wires the trigger to the card: show the panel at the mouse, emit the start event in translate mode, spawn `llm::run` with the translate parameters, and hand the handle to `InFlight` (which aborts any previous request). Output contract:
  ```
  <translation>

  ---
  - **<phrase from the source>** — <note, in Russian>
  ```
  The `---` and the notes are omitted when there is nothing to explain. The prompt never comments on the quality of the source text: this is not a critique.
- **F1.5 — Fixtures.** Deliverable: `docs/translate-fixtures/` with 12 short texts (4 English, 4 Russian, 4 Dutch; in each language 2 idiomatic and 2 plain), run with the translate prompt and model through `evals/run.sh` (extended to take a prompt and model) or a sibling script. *Built as `evals/translate.sh`: run.sh is shaped around the critique's tag block and rubric, which a translation doesn't have. The file name carries the expectation (`en-*` → Russian, `*-idiom-*` → notes), so both guardrails below are checked mechanically.* Results are read by hand against the guardrails below.

**Exit guardrails — Phase F1 → F2**

| Guardrail | Criteria (pass/fail) | Status | Actual outcome |
|-----------|----------------------|--------|----------------|
| No false triggers | 50 ordinary single ⌘C across Slack, Safari, VS Code and Terminal → 0 translations | ✅ | 2026-11-25, `scripts/translate-guardrails.py`: 0 translations from 150 single ⌘C over 3 runs |
| Triggers everywhere | Double ⌘C triggers in each of those 4 apps, including with the Russian layout active | ✅ | TextEdit, Safari, VS Code and Slack each triggered (the misses were the script selecting the URL bar or an empty editor); Russian layout passes in TextEdit and Safari. **Terminal: never**, because Roman's Terminal has Secure Keyboard Entry on, which hides keystrokes from every other app. Accepted by Roman as a limitation, decision #45 |
| ⌥⌘E is not a trigger | 10 critiques, at least one that needed the capture retry → 0 translations | ✅ | 30 critiques over 3 runs → 0 translations. The retry never happened, so that case rests on the unit tests |
| ⌘C intact | Copy and paste behave normally in every app while redpen runs | ✅ | copy and paste round-tripped in TextEdit, Safari, VS Code and Slack whenever the script had focus |
| Direction | Fixtures: every English one → Russian, every Russian and Dutch one → English, 12/12 | ✅ | 2026-11-25, Sonnet 5 / `low`: 12/12 in each of 3 runs. For contrast Haiku 5.5 / `low` went wrong 3 times in 4 runs (Dutch and Russian kept out of English), backing #44 |
| Notes earn their place | Plain fixtures get no notes; each idiomatic one gets a note on its idiom | ✅ | Sonnet: 3/3 runs clean, every note in Russian, read by eye once. Haiku put a note on a plain text once |

#### Phase F2 — Card

| Step | Description | Status | Notes |
|------|-------------|--------|-------|
| F2.1 | Translate-mode render in `src/main.ts`: translation, then notes, streaming | ✅ | notes set off by a full-width rule like the verdict; a half-streamed `---` is held back; status reads "translating…". Checked in a browser render, light and dark |
| F2.2 | Mode carried through the events so the critique parser never sees translation output | ✅ | pulled into F1.4: without it the card was blank. `critique-start` carries `"critique"` or `"translation"` |
| F2.3 | Manual test entries in `docs/manual-tests.md`; README "Using it" row for double ⌘C | ✅ | §6 of manual-tests, scripted by `scripts/translate-guardrails.py`; README row landed with F1.4 |

**Steps (detail):**

- **F2.1 — Render.** Deliverable: the translation is the main text of the card; notes sit below a hairline as a short list, the source phrase in bold. Same tokens, font size and vibrancy as the critique card; `user-select: none` stays, as it is for the critique. *Reversed for the translation by #54 (Phase F3).*
- **F2.2 — Mode.** Deliverable: the start event carries `{ mode: "critique" | "translate" }` (or translation gets its own events; builder's call), and the webview dispatches the deltas to the matching renderer. A critique started after a translation, and the other way round, renders correctly.
- **F2.3 — Docs.** Deliverable: the F1/F2 guardrail checks written up in `docs/manual-tests.md` so they can be rerun on every Tauri or plugin bump; README gains a `⌘C ⌘C` row.

**Exit guardrails — Phase F2 → Epic F done**

| Guardrail | Criteria (pass/fail) | Status | Actual outcome |
|-----------|----------------------|--------|----------------|
| Speed | Double ⌘C → first translated token < 1 s p50, n=10 | ✅ | 2026-11-25: p50 758 ms, range 562–1331, measured from the second press (logged as "ms since the press") |
| Abort | Esc mid-stream → request aborted, no done event | ✅ | 2026-11-25, 1,000-char text, Esc right after the first token |
| Replace | Double ⌘C while a critique streams → critique aborted, translation shown | ✅ | 2026-11-25: no `critique done`, translation in 662 ms from the press |
| Dogfood | A week without opening the Google Translate tab; Roman's verdict recorded here | 🔲 | |

#### Phase F3 — Copy from the card

Asked for by Roman on 2026-12-20: nothing could be taken away from the card, so a translation had to be retyped. Decisions #54, #55.

| Step | Description | Status | Notes |
|------|-------------|--------|-------|
| F3.1 | Translation and notes select; the critique card stays `user-select: none` | ✅ | `-webkit-user-select` added on the body too, since WebKit ignores the bare property. `acceptFirstMouse` on, so a click or a drag reaches a panel that is never key |
| F3.2 | ⌘C copies the card's selection while the card is up | ✅ | the webview reports its selection; `panel.rs` grabs ⌘C only while the card is visible and the selection non-empty, under one lock with visibility. Status reads "copied" for a moment |
| F3.3 | Copy button: the translation alone, without the notes | ✅ | between the translation and the notes' rule, shown once the stream ends; `copy_text` writes the pasteboard. Checked in a browser render with a mocked Tauri: the copied text had no notes |
| F3.4 | Copy as an icon with a hover plate; hover made to work in a panel that is never key | ✅ | Roman, 2026-12-21: the text button looked poor. Icon after SF Symbols' doc.on.doc, a tick for 1.5 s after a copy. An always-on tracking area owned by the webview (#56). Checked in a browser render, light and dark; hover in the app needs Roman's eye |

**Steps (detail):**

- **F3.1 — Selectable.** Deliverable: `.translation` and `.tnotes` take `user-select: text`; nothing else in the card does. The window config sets `acceptFirstMouse`, without which the first click on a window that is never key may only try to focus it.
- **F3.2 — ⌘C.** Deliverable: a `selectionchange` listener invokes `card_selection` with the selected text, only in translation mode; `panel::set_selection` stores it and grabs ⌘C (the same `Grab` as Esc) while the card is visible with a non-empty selection; show and hide clear it. The grabbed press writes the selection with `MacClipboard::write_text` and emits `card-copied`. A grabbed press never reaches the double-⌘C monitor, so it cannot start a translation.
- **F3.3 — Button.** Deliverable: a Copy button after the last translation paragraph, rendered only after `critique-done`, copying `translationText` (the body before `---`, trimmed). The label turns to "Copied".

**Exit guardrails — Phase F3 → done**

| Guardrail | Criteria (pass/fail) | Status | Actual outcome |
|-----------|----------------------|--------|----------------|
| Select | A drag in the translation card selects text, the source app keeps focus, and the card stays up | ✅ | Roman, `tauri dev`, 2026-12-20: "всё нормально работает" across the four checks he was given; no per-check detail |
| ⌘C copies the card | Select in the card, ⌘C, ⌘V in the source app → the selected words, not the app's own selection; no new translation | ✅ | Roman, `tauri dev`, 2026-12-20: "всё нормально работает" across the four checks he was given; no per-check detail |
| ⌘C given back | After the card is dismissed (Esc, click outside), ⌘C copies in the app as before | ✅ | Roman, `tauri dev`, 2026-12-20: "всё нормально работает" across the four checks he was given; no per-check detail |
| Button | Copy, then ⌘V → the translation alone, no notes | ✅ | Roman, `tauri dev`, 2026-12-20: "всё нормально работает" across the four checks he was given; no per-check detail |
| Critique untouched | A drag in a critique card selects nothing | 🔲 | |
| Hover | The pointer over the Copy icon shows its plate while the source app keeps focus | 🔲 | |

---

### Epic G — Keyboard-layout switcher · Next

**Goal:** turn Caramba Switcher off for good. Text typed in the wrong layout ("ghbdtn") is fixed as it is typed ("привет") and the layout follows, and one configurable key converts the last word or the selection by hand. Roman runs it every day from the first build and reports what goes wrong; every bug is fixed in redpen, which Caramba never allowed (decision #57).
**Success metrics:** Roman uninstalls Caramba; across a week of his normal typing, at most one wrong auto-fix a day and every one undone by one press of the convert key; no shortcut ever turned into a switch; the switcher never goes quiet without saying why in the tray menu.

**Why, in Roman's words (2026-12-21):** Caramba has bugs that drive him mad, it is a black box, and his reports go nowhere. Two he named:

1. **A shortcut gets read as a mistyped word.** In Mimestream, the mail client, Roman uses Gmail's single-letter shortcuts; pressing `e` (archive) again and again makes Caramba treat the letters as wrong-layout text and act on them. The message list is not a text field, which is exactly what Caramba never checks.
2. **It stops switching until restarted.** Sometimes it goes quiet and stays quiet until the app is relaunched.

Both are anti-goals: a build that shows either one has failed, however well it switches otherwise. More bugs will come from memory; each gets a row in the G3 table as it does.

**Prior art, from a static teardown of Caramba Switcher Pro 2026.10.07 (2026-12-21):** a Rust core on the same `objc2` crates redpen uses, behind a Swift menu-bar shell. One active `CGEventTap` at HID level (key down/up, flags changed, left mouse); Accessibility is the only permission. It renders the buffered keycodes in both layouts with `UCKeyTranslate` and lets a classifier choose; the classifier's rules are a signed, compressed file downloaded from the vendor's CDN, not shipped in the app. The fix runs synchronously inside the tap callback: `TISSelectInputSource` with read-back and retry, Backspaces, then the same keycodes replayed at the session tap, below its own tap so they never come back through it. It never asks the target app anything through Accessibility, which is the likeliest root of bug 1. Their rules file is not used here (decision #60).

**Behaviour (agreed with Roman 2026-12-21):**

- **In scope:** automatic switching, and a convert key for the last word or the selection. The key is a setting: double Shift (default, as in Caramba), a lone Option tap, and the like.
- **Out of scope:** switching layouts with a lone Shift, typo autocorrect, ё restoration, paste without formatting. Roman uses none of them.
- **Languages:** the two layouts Roman has, U.S. and Russian. The switcher works between exactly one Latin and one Cyrillic keyboard layout among the enabled input sources; with any other set it stays off and the tray says why.
- **Daily use from day one, no shadow mode.** So the first build is conservative: a miss costs one press of the convert key, a wrong switch costs trust.
- **When it fixes:** at a word boundary only (space, Return, Tab, punctuation that is punctuation in both layouts), never mid-word. *Claude's call (#61): fewer wrong switches; mid-word can come later if Roman misses it.*
- **The convert key** on the last word swaps it to the other layout and switches the layout; on a selection it converts the selection. Pressed right after an auto-fix, it undoes that fix and adds the word to the exceptions, without asking (#62).
- **Never acts:** outside an editable text field; while secure input is on; on any key chord with ⌘ or ⌃ (the chord clears the buffer); in apps set to off.
- **Per-app modes:** `auto` (default), `manual` (convert key only), `off`, and `trust` (act without the text-field check, for apps that don't report their focus). Built in: Ghostty (`com.mitchellh.ghostty`) is `manual`, agreed with Roman: commands and paths are not dictionary words, so auto-fix would help little and misfire some. Telegram is the open case, see G2.4.
- **Off switch** in the tray menu. The menu also shows the switcher's state: on, off, or quiet and why (no permission, secure input held by an app, unsupported layouts, tap restarting).
- **Journal:** every auto-fix, convert and undo is appended to a local file: time, app bundle id, the word before and after. Only corrected words, never the keystroke stream. It is what Roman's "it broke again in Slack" gets debugged from.

#### Phase G1 — Detector probe (gate)

Before anything sits in the keystroke path, find out whether macOS's own spell checker can tell the layouts apart well and fast enough. Checked by hand on 2026-12-21: `NSSpellChecker` on this Mac has `en` and `ru`; "ghbdtn" is misspelled in English and its Russian rendering "привет" is correct, "git" is correct and "пше" is not.

| Step | Description | Status | Notes |
|------|-------------|--------|-------|
| G1.1 | `switcher/layout.rs`: find the Latin and Cyrillic layouts, render a keycode sequence in either with `UCKeyTranslate` | ✅ | Raw `extern "C"` against Carbon and CoreFoundation; `Layout` copies the `uchr` data so rendering works on any thread. **Text Input Sources abort the process (SIGABRT) when called off the main thread**, so the real-layout checks live in `tests/layouts.rs` with `harness = false` (11 checks: ghbdtn→привет, хорошо↔[jhjij, ё, capitals). This shapes G2.2/G2.3 |
| G1.2 | `switcher/detect.rs`: the decision rule, pure, over an injected spell-check trait; unit tests with a fake dictionary | ✅ | 13 tests, 17 after G1.3. The shape filter became one clause: the other reading must be letters of its own script (inner `-`, English `'`), which covers digits, URLs, paths and number plates without a list. `Keep` names each reason so the probe can count them |
| G1.3 | Probe: the rule over a word corpus with the real `NSSpellChecker`; prints false switches, misses and latency | ✅ | `cargo run --release --example switch_probe` (outside Claude's sandbox: it blocks the spell service), 3 s for 20,000 decisions; `--check ru слово` asks the checker about single words. The first run failed the catch guardrail (English 93.6%): the corpus is lowercase and the checker rejects "london" and "москва", so names were most misses. Two clauses came from it (#65): a name typed lowercase counts on the other reading, and a reading with no vowel is not a word. The checkers accept every all-caps string and every capitalised pair of letters, so words typed in caps never switch (an example, not a second bin, so `tauri build` still finds one binary). Corpus: `scripts/switch-corpus.py` fetches the top 5,000 words per language from wordfreq (CC BY-SA 4.0) into git-ignored `evals/.out/switcher/`; hard cases are hand-made in `docs/switcher-hard-cases.tsv` |

**Steps (detail):**

- **G1.1 — Layouts.** Deliverable: `TISCreateInputSourceList` filtered to enabled keyboard layouts (input methods that are not layouts, such as Character Palette and Press and Hold, both enabled on Roman's Mac, are ignored); Roman's are U.S. and Apple "Russian", not "Russian – PC"; classify each as Latin or Cyrillic by rendering the letter keys; `render(keys: &[(keycode, flags)], layout) -> String` through `UCKeyTranslate` with the layout's `kTISPropertyUnicodeKeyLayoutData`, keeping dead-key state. No hand-written character tables: the Mac "Russian" layout and "Russian – PC" put punctuation on different keys, and rendering handles both. TIS and `UCKeyTranslate` have no objc2 binding; a small `extern "C"` block against Carbon is expected.
- **G1.2 — Rule.** Deliverable: `fn decide(typed: &str, other: &str, ctx) -> Decision` where `typed` is the word as rendered in the active layout and `other` the same keys in the other one. v1 rule, conservative on purpose: switch only if `typed` is misspelled in its language, `other` is spelled correctly in its language, the word is at least 2 letters, it matches no shape filter (digits mixed with letters, URL- or path-like, all caps of 2–5 letters, which are likely abbreviations), and it is not in the exceptions. A run of one repeated letter ("eee") is never a word. Both unknown → leave it alone. Tests cover each clause with a fake dictionary.
- **G1.3 — Probe.** Deliverable: `cargo run --example switch_probe -- <corpus>` that runs G1.2 against the real spell checker. The corpus has four parts: common English words typed right, common Russian words typed right, the Russian ones typed on the U.S. layout, the English ones typed on the Russian layout; plus a hand-made list of hard cases (short words, abbreviations, names, code identifiers, mixed RU/EN slang). Word lists come from openly licensed frequency lists; if a licence does not allow committing them, they stay in a git-ignored folder like `evals/.out` and a script fetches them.

**Exit guardrails — Phase G1 → G2**

| Guardrail | Criteria (pass/fail) | Status | Actual outcome |
|-----------|----------------------|--------|----------------|
| No wrong switches | Top 5,000 English and top 5,000 Russian words typed in the right layout: at most 10 in each would be switched | ✅ | 7 English (ve, jr, tim, ceo, nba, gen, dj), 2 Russian (рф → ha, кн → ry); all lowercase abbreviations or names, which typed with their capitals would stay. Was 8 / 9 before #65 |
| Catches | The same words typed in the wrong layout, 3+ letters: at least 95% would be switched | ✅ | English 98.9% (4,824 / 4,877), Russian 99.1% (4,848 / 4,892). Misses: lowercase abbreviations (сша, нато, fbi), British spellings (the `en` checker is American), and 37 words whose wrong reading is a word too (her → рук, here → руку, but → иге) |
| Fast enough for the tap | One decision (two spell checks) p99 ≤ 5 ms, called from a non-main thread | ✅ | Worker thread: p50 0.11 ms, p99 0.32 ms, max 3–10 ms across runs, first call 0.1 ms; a 400-word sample answered the same on the main thread |
| Hard cases read | Roman has read the false switches and misses on the hard-case list and accepts them | ✅ | 61 of 62 as expected. The one off: "ну" typed on the U.S. layout is "ye", an English word, so it stays; the convert key fixes it. Roman read the lists 2026-12-21: "Списки терпимы, начинай G2" |

If the spell checker fails on speed or threading, the fallback is bundled word lists compiled into an `fst` automaton, the same shape as Caramba's dictionary. That is a decision row, not a silent swap.

#### Phase G2 — A switcher Roman can run

Everything needed to turn Caramba off on day one.

| Step | Description | Status | Notes |
|------|-------------|--------|-------|
| G2.1 | `switcher/keys.rs`: key buffer, word boundaries, reset rules, modifier-tap gestures; pure, injected events and clock | ✅ | 26 tests. Which keys are letters comes from the layout pair (the comma key is "б", so "ghbdtn," is one word). *Claude's calls:* ⌥ chords clear like ⌘/⌃ (they type special characters, not letters); Return, Enter and Tab end a word but keep nothing for the convert key, since they may send it; Backspace after the space reopens the last word; a word past 32 keys is a token and ignored; extra boundaries after a word ("ghbdtn! ") stay with it, up to four; left and right of a modifier make one double (left Shift then right Shift counts) |
| G2.2 | `switcher/run.rs`: active `CGEventTap` on its own run-loop thread; secure-input bypass; `catch_unwind` around the callback | ✅ | Built, not yet run by hand. HID-level tap for key down, flags changed and left/right mouse down, on `redpen-switcher-tap`. Decided here (#66): the tap stays off the main thread and only the layout switch hops to main, waiting ≤ 250 ms. The layout a key was typed in comes from a main-thread cache of the current layout, cross-checked against the character the event carries; on disagreement the key is untracked, and the first five disagreements are logged. No secure-input call in the callback: macOS hides keys from every tap then anyway, and the watchdog reports it. **First click froze the app** (Roman, 2026-12-21): a `match` on a mutex guard kept the layout cache locked while loading it again, on the main thread. Fixed; the tray now loads layouts on main and starts the tap on another thread, one start at a time. **Went quiet after a layout switched by hand** (Roman, 0.1.6, 2026-12-22): AppKit suspends distributed notifications while an app is inactive once it has been active (a launch, a tray click), so the layout record missed ⌃Space, every letter disagreed with it and nothing was fixed. Fixed (#68): the observer is a CoreFoundation one with deliver-immediately, a disagreement makes main read the layout again, and an untracked letter drops the rest of its word |
| G2.3 | `switcher/engine.rs` + `run.rs`: switch layout with read-back and retry, Backspaces, replay keycodes at the session tap | ✅ | The plan is pure and tested (`engine.rs`, 10 tests); `run.rs` carries it out. Each replayed key carries its character, set from the target layout, so an app types the right letter even if the switch hasn't reached it. Events are stamped so the tap never acts on its own |
| G2.4 | Editable-field check through Accessibility, cached off the tap thread; Telegram probe | 🔄 | `focus.rs` on its own thread: asked on app switch, 80 ms after a click, and at most every 500 ms while keys arrive. Text means role or subrole AXTextField, AXTextArea, AXComboBox, AXSearchField, or an `AXEditableAncestor` (web). A settable `AXValue` was left out: sliders and checkboxes have one, and a wrong yes is bug 1. **Telegram probe still to do with Roman**: the log prints one line per app with what focus answered; Telegram is `trust` by default until then |
| G2.5 | Watchdog: tap alive and enabled, re-create if not; state shown in the tray | ✅ | Built, not yet run by hand. Every 2 s: port invalid → new tap; disabled → enabled; Accessibility gone → tap stopped and "needs Accessibility" in the tray, retried; secure input → "paused in a password field". The callback re-enables at once on a timeout or user-input disable. Wake and unlock rely on the 2 s check rather than their own notifications |
| G2.6 | Convert key for the last word and undo of the last auto-fix; exceptions in config | ✅ | Built, not yet run by hand. Convert takes the current word without the letter before it; the last word with its boundaries and the letter when it becomes a one-letter word there; an undo takes back exactly what the fix did and appends the restored word to `switcher-exceptions.txt` |
| G2.7 | Config fields, tray off switch, journal file; README and config.example.jsonc | ✅ | Tray item "Layout Switcher" (check mark; its text names any quiet state); `state.json`; `switcher_key`, `switcher_exceptions`, `switcher_apps`, `switcher_delays` (each capped at 200 ms), hot-reloaded. `switcher.log`: UTC time, bundle id, fix/convert/undo, before, after; trimmed to 1,000 lines. File writes happen on a chores thread, never in the callback |
| G2.8 | Symbol pairs: on the Cyrillic layout `ЭЭ` → `""`, `-Ю` → `->`, `=Ю` → `=>`, `Б-` → `<-` at the second key | ✅ | Built, not yet run by hand. `keys::SYMBOLS` (4 pairs, checked on the real layouts in `tests/layouts.rs`); `Action::Symbols` → `engine::plan_symbols`: delete 1, retype both keys with their U.S. characters, the layout stays (#69). Same text-field and app-mode check as a fix; the convert key right after takes it back, without an exception. Journal kind `symbols`. Found on the way: `-` types the same on both layouts and counted as a disagreement on Russian, so `-Ю` could never fire and `кто-то` broke the buffer; a shared key now agrees with the current layout |
| G2.9 | Debug log: the switcher's notes in `switcher-debug.log` | ✅ | Built, not yet run by hand. The installed app has no terminal, so `focus in …`, status changes, `layout disagreement` (at most one line in 5 s, without the character) and `held back "x" → "y": focus …` (a fix the text-field check stopped, with the element's role) go to a file next to `switcher.log`, trimmed to 1,000 lines (#70). For Roman's misses of `xnj,` → «чтоб», which the same chain fixes on his layouts |
| G2.10 | Separators between digits: on the Cyrillic layout `10Ж30` → `10:30`, `3ю5` → `3.5`, `3б5` → `3,5` at the digit after | ✅ | Built, not yet run by hand. `keys::SEPARATORS` and `DIGITS` (top row and keypad, checked on the real layouts); the rest is G2.8's path: `Action::Symbols`, the layout stays, the convert key takes one back. The digit that fixed one separator can start the next (`10Ж30Ж15`) (#72) |
| G2.11 | Word frequency where spelling can't decide | ✅ | Built, not yet run by hand. `data/switcher-ties.tsv`, about 1,440 words generated by `scripts/switch-freq.py` and `examples/switch_ties.rs` from 976,000: a misspelled string people do write is kept unless the other reading is 10 times commoner (`ey`/`ун`), a real word is fixed if the other is 100 times commoner (`рун`/`hey`) (#73). Probe on the 5,000-word lists: false switches 1 EN / 1 RU (were 7 / 2), catches 99.2% / 99.2% (were 98.9% / 99.1%), p99 0.33 ms. `шт` and `ща` are excepted by hand: everyday Russian the lists undercount (Roman). Of the four wrong fixes in Roman's journal it stops three, and none of the 75 other distinct ones |
| G2.12 | Learning from the convert key, into config.json | ✅ | Built, not yet run by hand. `learn.rs`: a fix taken back → `switcher_exceptions`; a word converted by hand that the rule would have left → `switcher_always`, at once if what was typed is no word, the second time if it is (the first waits in `state.json`). Converted back → forgotten; the last word wins. A word set by hand is no longer fixed back at its end. `config::edit` changes only these two lists and refuses a config that doesn't parse (#74). `switcher-exceptions.txt` is moved in once |

**Steps (detail):**

- **G2.1 — Keys.** Deliverable: a buffer of `(keycode, flags, layout)` since the last boundary. Cleared by: any key with ⌘ or ⌃, a mouse click, an app switch, arrows, Home/End/Page keys, Esc, Delete-forward, and a layout change mid-word (Caps Lock may switch layouts on this Mac: `TISRomanSwitchState = 1`). Backspace pops one key. A boundary is a key that is not a letter in either layout. *Claude's call, from the builder check:* the last finished word, its boundary key and its layout are kept until the next word starts or the same events clear them, so the convert key still reaches a miss noticed after the space (a miss is only visible then). And a fix also takes back a one-letter word typed in the same layout right before it, one space apart, when that letter is a word in the other language: "Z levf" → "Я думаю", not "Z думаю"; the 2-letter minimum would otherwise strand it. The gesture recogniser reads `flagsChanged` only: a tap is a modifier down and up with no other key between, within ~300 ms; a double is two taps within ~400 ms; left and right modifiers are told apart by keycode. Unit-tested like `doublecopy.rs`: no keyboard, no wall clock. A shortcut typed in an app (bug 1) is a test case here: ⌘K then letters, and single-letter app shortcuts outside a text field, never produce a fix.
- **G2.2 — Tap.** Deliverable: `CGEventTapCreate(kCGHIDEventTap, head insert, default option)` for key down/up, flags changed and left mouse down, on a dedicated thread with its own `CFRunLoop`. The callback does the least possible: secure input on (`IsSecureEventInputEnabled`) → pass through untouched; otherwise feed `keys.rs`. **Found in G1.1: TIS calls abort the process off the main thread**, and the fix needs `TISSelectInputSource`; so either the tap lives on the main run loop (as Caramba's Swift shell most likely has it) or the switch hops to main and the callback waits for it. Decide here, measured. Every callback body runs inside `catch_unwind`; a panic logs, clears the buffer and passes the event through. **No Accessibility call and no blocking I/O inside the callback**, ever: a slow callback stalls typing in every app, and macOS disables a tap that is too slow.
- **G2.3 — Fix.** Deliverable: on a boundary that `decide` says to switch: hold the boundary key (return `NULL`), `TISSelectInputSource` the other layout, read it back and retry (≤ 5 times, 20 ms apart), post Backspaces for the word, replay its keycodes, then re-post the boundary key; all events from a private `CGEventSource`, posted at `kCGSessionEventTap`, so they never re-enter our HID-level tap. The fix runs synchronously in the callback, as Caramba's does: keys the user types meanwhile queue behind it and land in order. Budget ≤ 50 ms for a 10-letter word; delays are config values so a slow app can be given more. The double-⌘C detector is not involved: no ⌘C is sent.
- **G2.4 — Editable field.** Deliverable: a cached `focus_is_text: Option<bool>`, refreshed on a worker thread on app activation, after each mouse click, and at most every 500 ms while keys arrive. Editable means the focused element's role is a text field, text area, combo box or search field, or it reports `AXEditable`/a settable `AXValue`. Unknown counts as not editable: a miss, never a wrong switch. Reuses `anchor.rs`'s focused-element lookup and its messaging timeout.
  **Telegram** (`ru.keepcoder.Telegram`, native) is the hard case: in D1 it reported no focused element, and a 49-node tree walk found nothing focused, so this rule would leave the switcher dead in the app where Roman types the most Russian. Roman's call: test it and find something. Tries, in order: the system-wide element's `AXFocusedUIElement` (not the app's); setting `AXManualAccessibility` / `AXEnhancedUserInterface` for Telegram at activation, as Epic D does for Electron and Chromium; a deeper walk for a text area with a selected-text range. If none works, Telegram goes to `trust`: there only the ⌘/⌃ reset guards against bug 1, which Telegram's lack of single-letter shortcuts makes a small risk. What worked is recorded in this step's notes.
- **G2.5 — Watchdog.** Deliverable: every 2 s, `CGEventTapIsEnabled`; on `kCGEventTapDisabledByTimeout` or `…ByUserInput` the callback re-enables at once; if re-enabling fails or the tap is gone, tear down and create a new one; Accessibility revoked → state "no permission" and retry every 5 s. Also re-created after wake from sleep and screen unlock. The tray shows the state and its reason (bug 2: never quiet without saying why).
- **G2.6 — Convert and undo.** Deliverable: the configured gesture converts the word being typed, or if there is none the last finished word with its boundary key retyped after it (Backspaces + replay in the other layout + switch the layout); with neither it converts the selection (G3.1 brings that; until then it does nothing). Pressed within ~5 s of an auto-fix and before any other key, it reverts that fix exactly, and adds the word to `switcher-exceptions.txt` next to config.json, one word per line, hot-reloaded. Not into config.json itself: that file is strict JSON written once at creation and edited by hand from then on, and rewriting it from code would reorder or drop what Roman wrote. The exceptions are the union of that file and `switcher_exceptions`. The journal records the undo.
- **G2.7 — Config and tray.** Deliverable: on/off is a tray item, not a config field, saved in `state.json` next to config.json, which the app owns and nobody edits by hand. Default off: an active keyboard tap is not something a public app turns on unasked. *Claude's call:* config.json is never written by code (#62), and a tray toggle that forgot itself at every launch would look exactly like bug 2. Config fields: `switcher_key` (`"double_shift"` default; `"option"`, `"right_option"`, `"double_option"`, `"right_command"`), `switcher_exceptions` (words), `switcher_apps` (bundle id → `auto` / `manual` / `off` / `trust`, over the built-in defaults), `switcher_delays` (layout switch, before retype). All hot-reload. The journal is `switcher.log` next to config.json, last 1,000 entries.

**Exit guardrails — Phase G2 → G3**

| Guardrail | Criteria (pass/fail) | Status | Actual outcome |
|-----------|----------------------|--------|----------------|
| Fixes in the apps Roman lives in | "ghbdtn " → "привет " and "руддщ " → "hello " in TextEdit, Safari, Chrome, VS Code, Slack, Telegram, Mimestream (compose) | 🔄 | Mimestream: Roman, 2026-12-22, "Mimestream работает четко". The other apps not reported yet |
| Shortcuts never switch (bug 1) | Mimestream message list: `e` pressed 30 times, then `j`, `k`, `r`, `a`, `#` → 0 fixes, 0 layout changes. Gmail in Chrome, same keys → 0. In each app above, 20 ⌘/⌃ shortcuts followed by letters → no fix that spans the shortcut | 🔄 | Mimestream passes (Roman, 2026-12-22, "Mimestream работает четко"). Gmail in Chrome and the 20-shortcut run not reported yet |
| Ghostty | Auto-fix never fires; the convert key converts the last word | 🔲 | |
| Never quiet (bug 2) | Tap disabled by force, sleep/wake, lock/unlock, Accessibility off and on, secure input on and off → switching back within 5 s each time, no relaunch; the tray named the state meanwhile. Also: open the tray menu, click back into an app, switch the layout by hand (⌃Space), type a word in the wrong layout → fixed | 🔲 | 2026-12-22: the hand switch failed in 0.1.6 (no fixes after ⌃Space until the tray was opened); fixed, see G2.2 and #68. The rest not yet run 2026-12-28: failed in 0.1.8, words dropped now and then until the field or window changed; two causes fixed (#71), to be confirmed in use |
| Typing never stalls | 100 fixes while typing at full speed: no dropped or reordered keys; callback p99 < 2 ms on keys that are not word boundaries, and within G1's 5 ms on a boundary the detector leaves alone | 🔲 | |
| Undo | Convert key right after a wrong auto-fix restores the original and lists the word in exceptions; right after a symbol pair, restores the pair and lists nothing | 🔲 | |
| Nothing else broke | ⌥⌘E, double ⌘C and Esc on the card behave as before with the switcher on | 🔲 | |

#### Phase G3 — Selection, and the bugs Roman finds

| Step | Description | Status | Notes |
|------|-------------|--------|-------|
| G3.1 | Convert key on a selection: copy, convert, paste, restore the pasteboard | 🔲 | |
| G3.2 | Per-app delays and quirks from the journal | 🔲 | |
| G3.3 | Bugs from daily use: one row each, as Roman reports them | 🔄 | **ChatGPT for Mac: nothing fixed** (0.1.9, 2026-12-28; log: `held back "ghbdtn" → "привет": focus None`). Its Chromium was never asked for its accessibility tree; fixed in 0.1.10 (#75); with the tree switched on by hand in the running app Roman confirmed it works |

- **G3.1 — Selection.** Deliverable: `capture.rs` copies the selection (same snapshot and change-count discipline), each character is mapped to the other layout through the G1.1 renderer's inverse, the result goes on the pasteboard, ⌘V is sent by raw keycode (decision #27), and the original pasteboard comes back once the paste has landed. This is redpen's first paste path; it exists only here (#58). The layout switches to the converted text's language.
- **G3.2 — App quirks.** Deliverable: a table keyed by bundle id → {delays, Backspace variant, off}, filled from journal evidence, not guessed. Caramba needed exactly this (remote-tuned delays, a Control+Backspace variant, a space-then-delete variant).
- **G3.3 — Daily bugs.** Each report from Roman becomes a row here with the journal lines that show it, then a test in `keys.rs` or `detect.rs` where it can be expressed as one.

**Exit guardrails — Phase G3 → Epic G done**

| Guardrail | Criteria (pass/fail) | Status | Actual outcome |
|-----------|----------------------|--------|----------------|
| Selection | A selected word or sentence converts in TextEdit, Safari, Slack, VS Code; the pasteboard is back as it was | 🔲 | |
| Dogfood | Seven days with Caramba uninstalled; wrong auto-fixes ≤ 1 a day by the journal; Roman's verdict here | 🔲 | |

---

## 5. Risk register

| Risk | Likelihood | Impact | Mitigation |
|------|------------|--------|------------|
| Prompt yields generic advice, not real critique | Med | **Fatal** | Phase A3 is a hard gate with a kill criterion — before any UI investment |
| `tauri-nspanel` breakage/abandonment (git dependency) | Med | High | Pin to commit; the panel code is isolated in one module; worst case is a Swift shim for the panel too |
| Focus stealing regressions (the two-path problem) | Med | High | Guardrail B1 is explicit about it; manual test on every Tauri/plugin bump |
| Clipboard managers racing the snapshot/restore | Med | Med | changeCount discipline from A1.3; tested against Raycast clipboard history in guardrail A1 |
| Secure-input fields blocking synthetic ⌘C | High | Low | Graceful 2 s timeout with a human-readable error; documented limitation |
| Accessibility permission reset after each dev rebuild | High | Low (annoyance) | Closed for local builds by `scripts/dev-cert.sh`: a certificate moves the designated requirement off the binary hash, so one grant survives every later build. Releases stay ad-hoc and still reset on update — that needs a Developer ID |
| Apple ships a "teach me" / learner mode in Writing Tools | Low | High | Personal tool, not a business — impact is motivational, not financial. Journal + own-prompt control remain out of Apple's scope; re-evaluate at each WWDC |
| Double ⌘C misfires or interferes with ordinary copy | Low | Med | Passive monitor never consumes ⌘C; suppressed during ⌥⌘E capture; F1 guardrails count false triggers |
| Ru→en translation becomes a ghostwriter and erodes the critique habit | Med | Med | Separate mode; the critique card stays `user-select: none` (the translation card selects since #54, so the guard is now the habit, not the UI); Roman's dogfood verdict (F2) |
| A slow or panicking tap callback stalls typing in every app | Med | High | Nothing slow in the callback (no AX, no I/O); `catch_unwind`; p99 guardrail in G2; macOS disables a slow tap, and the watchdog brings it back |
| The detector switches correct words, and Roman stops trusting it | Med | High | G1 gate on real word lists before G2; conservative rule (both spellings must agree, boundary only); undo + exception on one key; journal |
| `NSSpellChecker` is too slow or not usable off the main thread | Med | Med | Measured in G1; fallback is bundled open word lists in an `fst`, by decision row |
| Backspace-and-retype misbehaves in some apps (terminals, Electron, inline completion) | High | Med | Configurable delays; per-app quirk table filled from the journal (G3.2) |
| Every keystroke passes through redpen | Low | High | Buffer in memory only, cleared at each boundary; journal holds corrected words only, locally; nothing leaves the machine |
| The fast model tier rejects `effort` or adaptive thinking | Med | Low | Gate per model like `fallbacks` (#24); checked against the live API in F1.3 |
| Double ⌘C is blind wherever secure input is on (Terminal's Secure Keyboard Entry, password fields). **A running Terminal with Secure Keyboard Entry holds it from the background too, blinding double ⌘C in every app** | High for Terminal users | Med | macOS hides keystrokes from global monitors there; no observing API can see them. Documented limitation, same as capture under secure input |

---

## 6. Decision log

| # | Date | Decision | Context | Decided by |
|---|------|----------|---------|------------|
| 1 | 2026-08-26 | The app never modifies the user's text | Core thesis: replacement tools fix the text and stagnate the skill; critique-only builds the skill | Roman |
| 2 | 2026-08-26 | Prototype-in-Raycast path rejected | Considered and declined twice; going straight to a native app | Roman |
| 3 | 2026-08-26 | Tauri over Swift/SwiftUI | UI is the differentiator; CSS iteration speed wins; native surface small | Roman |
| 4 | 2026-08-26 | Clipboard-based capture, not AX | AX capture fails in Electron/browsers — exactly the target apps; ⌘C simulation is universal (technique observed in WritingTools) | Roman |
| 5 | 2026-08-26 | Fork of WritingTools rejected; zero code copied (GPL-3.0) | Its architecture is built around replace-text commands; only ~2 files were relevant; techniques reimplemented instead | Roman |
| 6 | 2026-08-26 | Response contract includes trailing json tags from day 1 | Journal ships in v2, but retraining a prompt/parser later is costlier than carrying tags now | Roman |
| 7 | 2026-08-26 | Anthropic-only + configurable base_url in v1 | Multi-provider cut from MVP; base_url covers proxies/compatible APIs | Roman |
| 8 | 2026-08-26 | Config = JSON file, no settings UI in MVP | Prompt tuning happens in an editor many times a day | Roman |
| 9 | 2026-08-26 | Caret positioning via Swift shim (swift-rs), deferred to v1.1 | AX is a C API; ~120 lines of unsafe Rust FFI vs 15 lines of Swift; mouse position is good enough for MVP | Roman |
| 10 | 2026-08-26 | Ugly-first build order: pipeline+prompt before any styling | The risky unknown is critique quality, not the panel | Roman |
| 11 | 2026-08-26 | ~~Repo visibility: undecided~~ **— superseded by #34** | No commercial plans stated; all deps MIT/Apache so either way stays open | Roman |
| 12 | 2026-08-26 | Pace: evenings/weekends | Side project next to full-time work | Roman |
| 13 | 2026-08-26 | Proceed despite overlap with Apple Intelligence Writing Tools | Apple (macOS 26) covers select→popup→proofread-with-explanations, incl. custom rewrite prompts. Overlap acknowledged; redpen's value is concentrated in never-replace flow, L1-aware naturalness critique, and the error journal — see §1 Positioning. Panel UX itself is commodity | Roman |
| 14 | 2026-08-26 | Phase A3 runs before A1 and A2 | The kill criterion says "stop before building any UI", but it is unexecutable once A1+A2 exist — sunk cost decides instead. A3 depends on neither; the harness is bash + curl. Reaching the gate costs one evening rather than several weekends | Roman |
| 15 | 2026-08-26 | ~~Default model `claude-opus-5`~~ **— superseded by #25** | Closes the open question. Critique quality *is* the product, so no downgrade for cost; at personal volume on short texts the difference is rounding error. `model` stays config-driven, so it is a one-line change | Roman |
| 16 | 2026-08-26 | Latency is tuned with `effort`, never by disabling thinking | On Opus 5 adaptive thinking is on by default and thinking `display` defaults to `"omitted"` — the panel would show a blank card for seconds and fail the A2 guardrail as written. `thinking: {type: "disabled"}` is rejected as the fix: it leaks `<thinking>` tags and can write tool calls into visible text. Use `effort: low`/`medium`. Consequence: A3 must evaluate at the shipping effort, or corpus results do not transfer | Roman |
| 17 | 2026-08-26 | Tag vocabulary fixed at 20 tags for v1 | Freeform tags make Epic E unaggregatable — "14 article misses this month" needs a stable key. Tags repeat per occurrence rather than dedupe, because frequency is the whole signal. The list lives in the prompt; the harness extracts and validates against it | Roman |
| 18 | 2026-08-26 | The prompt must never emit a whole-text rewrite | Decision #1 is enforced in the *app* by having no paste path — but the prompt can defeat it unaided: a clean corrected version in the output just gets copied, and the pedagogy is gone. Per-fragment rewrites only | Roman |
| 19 | 2026-08-26 | Eval harness is bash + curl, and is kept permanently | Reaches the gate with no Rust toolchain, then becomes the prompt regression suite after v1. Rust has no official Anthropic SDK, so raw HTTP is the path in the app too | Roman |
| 20 | 2026-08-26 | Frontend is Vite + vanilla TypeScript, no framework | Decision #3 bought Tauri for CSS iteration speed; a framework adds weight without helping a single streaming card. Vite gives HMR, which is the part that actually matters for C1 | Roman |
| 21 | 2026-08-26 | macOS activation policy is `Accessory`, set at scaffold time | Not cosmetic: a regular-policy app activates when its window shows, which would defeat Epic B before it starts. Cheaper to set now than to debug as focus theft later | Roman |
| 22 | 2026-08-26 | Rubric gains a `correctly-silent` pass label | The corpus turned out to contain several short messages with genuinely nothing to critique. Under useful/water/wrong, correct restraint on those scores as a miss, so a prompt behaving exactly as designed could trip the kill criterion. Silence on a clean text is a pass, not a failure — the bar stays at 15/20 | Roman |
| 23 | 2026-08-26 | Config references the prompt by path; the live JSON carries no comments | Two corrections to A2.1 as originally written. Inlining a 141-line prompt as an escaped JSON string is unreadable and uneditable, which defeats decision #8's own rationale — so it is `system_prompt_path`, pointing at the repo so no second copy can drift. And a "commented default" is not buildable: JSON has no comments and both `jq` and `serde_json` reject them, verified. The annotated copy is `config.example.jsonc`, which nothing parses | Roman |
| 24 | 2026-08-26 | `fallbacks` is gated on the model tier, not sent unconditionally | Verified against the live API: `'claude-sonnet-5' does not support the fallbacks parameter` — it is Opus-5/Fable-5-tier only. The harness now sends the parameter and its beta header only for those models, so switching `model` in config cannot silently 400 every call | Roman |
| 25 | 2026-08-26 | Default model is `claude-sonnet-5` — reverses #15 | Roman's call after run 1 of the gate. $2/$10 per MTok against Opus 5's $5/$25, on a tool fired dozens of times a day. Two consequences carried forward: this tier rejects `fallbacks` (#24), and the A3 gate now certifies *this* model plus the prompt — switching back to Opus means re-running the corpus, for the same reason effort must match production (#16) | Roman |
| 26 | 2026-08-26 | Prompt v2 adds a `typo` tag, quarantined from the Epic E digest | Without a bucket for them, typos were being misfiled into *learnable* categories — run 1 tagged the doubled article in "the the build-up" as `article-extra`, which would have shown up in the journal as an article weakness it is not. Tagged for integrity, excluded from the digest: typo frequency is not something to practise. **Measured cost:** the tag reads to the model as licence — it fired in 5/20 outputs and `15-text` lost its correctly-silent verdict to a note about capitalising "i". The "never the only thing you say" cap is advisory and did not hold; v3 must make it mechanical | Roman |
| 27 | 2026-08-26 | Synthetic shortcuts use raw keycodes, never `Key::Unicode` | `Key::Unicode('c')` resolves the character through the *active keyboard layout*; when that lookup fails — which it does with a non-Latin layout frontmost, and this app is built for a Russian speaker — enigo falls back to keycode 0. `kVK_ANSI_A` **is** 0, so redpen sent ⌘A: the target app selected all, nothing reached the pasteboard, and capture failed looking like secure input. Now `kVK_ANSI_C` (0x08) directly. Note the 7 capture unit tests could not have caught this: they inject the keystroke as a closure, so the one wrong line is never exercised — only the manual matrix covers it | Roman |
| 28 | 2026-08-26 | All AppKit calls are dispatched to the main thread inside `panel.rs` | Cost a hard crash (`SIGTRAP`, `"Must only be used from the main thread"`, `-[NSWindow _doOrderWindow:]`): capture deliberately runs on its own thread, and it called `order_front_regardless` straight into AppKit. Tauri's own `window.show()` hides this by dispatching internally; `tauri-nspanel` sends the ObjC message directly, so swapping one for the other silently moved a thread requirement onto the caller. The dispatch now lives behind `panel::show`/`panel::hide` so no call site can reintroduce it | Roman |
| 29 | 2026-08-26 | Panel positioning never leaves AppKit screen coordinates | `mouseLocation`, `NSScreen::frame`, `visibleFrame` and `setFrameOrigin` all share one bottom-left, y-up space spanning every display, so containment and clamping are plain comparisons. The "classic two-monitor off-screen bug" the spec warns about comes from mixing that with the top-left y-down space Tauri's `set_position` and the AX APIs use — the flip needs the *primary* screen's height, and taking it from the wrong screen throws the panel a whole display away. Never converting cannot convert wrongly | Roman |
| 30 | 2026-08-26 | Dismissal uses global NSEvent *monitors*, not a registered Esc shortcut | A non-activating panel never becomes key, so no keystroke reaches the webview and the A2.3 JS listener is permanently dead code (removed, not patched). Registering Esc as a global shortcut was the alternative and was rejected: it would swallow Esc system-wide while the panel is open, breaking vim, dialogs and every modal. A global monitor observes without consuming, so Esc both reaches the source app and dismisses the panel | Roman |
| 31 | 2026-08-26 | The panel shows *before* capture, not after | Waiting for capture and then the first token put it on screen ~1.4 s after the press against a 300 ms guardrail; showing first measures 3 ms. This is only correct because B1.2 made the panel non-activating — the synthetic ⌘C still lands in the source app. The same change before Epic B would have copied from redpen's own empty window, which is what the old comment in `lib.rs` warned about. Side benefit: capture failures now reach the user instead of only the log | Roman |
| 32 | 2026-08-26 | The panel's style mask is `empty().nonactivating_panel()`, never `StyleMask::new()` | `StyleMask::new()` is Titled\|Closable\|Miniaturizable\|Resizable. Applying it to a window the config created with `decorations: false` and `transparent: true` is a contradiction AppKit resolves by aborting the process — and because it happens inside an ObjC callback the only symptom is `panic in a function that cannot unwind` with an empty backtrace. Found by bisection (disable vibrancy → still crashed; revert the window flags → started), not by reading stack frames. Borderless is also simply correct for a chromeless card | Roman |
| 33 | 2026-08-28 | The icon settles amber vs crimson in favour of crimson, and ships as two separate drawings | C1.1 recorded a call for an amber mark that never reached code — `--removed` has been `#b03a4a` since the card was built, so SPEC and CSS had quietly drifted. Roman's call: the shipped colour wins. The app is *named* redpen, and an icon that previews the card has to use the card's own palette. Second half: the bundle icon and the menu-bar glyph cannot be one piece of art. A macOS template image is pure black plus alpha so the system can recolour it per appearance — reusing the colour icon there (which is what the scaffold did) draws it as-is and looks wrong in both light and dark bars. Verified by building each mark and looking at it: a full `└` elbow, legible in the card, reads as a capital **L** at menu-bar size, so the glyph is a different composition rather than a scaled-down copy | Roman |
| 34 | 2026-08-30 | Repo is public; CI on macOS runners, releases minisign-signed only | Resolves #11. Public makes the macOS runners free, which matters because the crate cannot build anywhere else — `mod panel;` is unconditional and tauri-nspanel/objc2/enigo are macOS-only. History was audited before the call: no key, no corpus, only the deliberately un-ignored `docs/corpus/README.md`. Signing means the **updater** key, not Apple: without a Developer ID the bundle stays ad-hoc, Gatekeeper still warns, and an update still costs the Accessibility grant — so the open question below stays open | Roman |
| 35 | 2026-10-20 | Corrections are drawn in the line itself, in a configurable style; `pen` is the default | Replaces C1.1's per-note choice between a compact form (the fix hanging off an elbow under the quote) and a stacked one (the whole rewrite on its own line). Now each note is one line where every struck run is followed by what replaces it, so the struck words and the fix are read in the same place. Three styles, chosen by `correction_style`: `pen` writes the fix above the struck words like a teacher's mark, `inline` puts it right after them, `tinted` does that on a coloured wash. Prototyped against the 74 real notes in `evals/.out`: 71 merge cleanly, and the 3 whose rewrite shares under 30% of the quote's words keep the stacked fallback, same rule as before. Two fixes came out of the sweep: marks wait until the Native line has finished streaming, and a rewrite that ends the sentence early ("this regard?" -> "this?") now strikes the words it dropped instead of treating them as untouched context. Known miss, also in the old renderer: a moved word ("…Light Mode plans" -> "the plans for … Light Mode") is not struck at its old place | Roman |
| 36 | 2026-10-20 | While the panel is up, Esc is a registered hotkey, so the first press closes redpen and nothing else | Partly reverses #30. A global monitor only observes, so the Esc that dismissed the panel also reached the source app — in Slack it left the conversation. #30 rejected registering Esc because it would swallow Esc system-wide while the panel is open; that cost turns out to be exactly one press, because that press closes the panel and the hide releases the key. Registration runs on a spawned thread: the plugin keeps its shortcut table locked while a handler runs, and both show (⌥⌘E) and hide (Esc) start inside one. The global monitor stays as the fallback if the grab fails | Roman |
| 37 | 2026-11-25 | Translation is a second mode, triggered by a double ⌘C | Roman's current loop for text he can't read is copy → Google Translate tab → paste → read → switch back. The card already does everything that loop needs except translate. Decision #1 still holds: there is no paste path in this mode either | Roman |
| 38 | 2026-11-25 | Double ⌘C is seen by a passive global key monitor, not a registered shortcut and not by polling the pasteboard | Registering ⌘C would swallow every copy system-wide. Polling `changeCount` fires on any copy (menu Copy, scripts, clipboard managers) and cannot tell a double ⌘C from noise. A monitor observes without consuming, is the mechanism #30 already uses, and needs no permission beyond Accessibility. A CGEventTap gives the same result with more code and possibly an Input Monitoring grant | Roman |
| 39 | 2026-11-25 | Direction is automatic: English → Russian, every other language → English; no setting | Roman's cases are en→ru, ru→en and nl→en. One rule covers all three with nothing to configure | Roman |
| 40 | 2026-11-25 | Ru→en translation is allowed despite #18 | #18 bans whole-text rewrites in the *critique*, where a clean version gets pasted and the lesson is lost. Translation is a separate mode with its own prompt, and Roman asked for ru→en explicitly. #18 still binds the critique prompt | Roman |
| 41 | 2026-11-25 | Translation comes with notes, not bare | Roman chose translation + notes over a bare Google-Translate-style result. Notes appear only where a literal reading misleads (idioms, false friends); plain text gets none | Roman |
| 42 | 2026-11-25 | Notes are in Russian; translation defaults to `claude-haiku-5-5` at effort `low` | Russian because it is Roman's L1 whichever way the text goes. A fast model because translation has to beat a browser tab, and separate `translate_model`/`translate_effort` keep the critique on Sonnet 5 at medium (#25). Thinking is not disabled (#16). Proposed by Claude, open to Roman's review | Claude |
| 43 | 2026-11-25 | The translate prompt is compiled in, with an optional `translate_prompt_path` override | The critique prompt is referenced by path (#23) because it is tuned daily; the translate prompt isn't, and translation should work with zero setup | Claude |
| 44 | 2026-11-25 | Translation defaults to `claude-sonnet-5` at effort `low`, not Haiku — reverses the model half of #42 | Sampled live on the same texts. Haiku 5.5 at `low` sent Dutch into Russian, echoed a Russian source and corrected itself mid-answer, left an English sentence untranslated, and calqued idioms; at `medium` it still read "on second thought" as "во-вторых". Sonnet 5 at `low` got every sample right ("ik heb er een hard hoofd in" → "I have my doubts", "table this" → отложить) with the first token in 0.5–1.1 s. Effort, not tier, stays the latency lever, as #16 says for the critique | Claude |
| 45 | 2026-11-25 | Double ⌘C not working in Terminal with Secure Keyboard Entry on is accepted as a limitation | Secure input hides keystrokes from every other process, and any way of observing them (NSEvent monitor, CGEventTap) is blind to it; only pasteboard polling would see the copies, and #38 rejected that for false triggers. Same class of limit as capture in a password field | Roman |
| 46 | 2026-11-25 | #45 stands with its wider reach: a Terminal running in the background with Secure Keyboard Entry blinds double ⌘C in every app, and that is accepted too | Found during the F2 run: a Terminal left open by the F1 script held secure input from the background, and no double ⌘C registered anywhere. Roman rarely opens Terminal (Ghostty is the daily terminal), so the cost is small; turning Secure Keyboard Entry off is the fix if it bites | Roman |
| 47 | 2026-11-25 | Epic D is pulled forward, and covers both the critique and the translation | Roman asked for the card to appear at the selected text rather than at the mouse. Both triggers show the same card, so both get it | Roman |
| 48 | 2026-11-25 | Epic D starts with a probe gate (D1) that can park it | What apps report through Accessibility can't be predicted, and the known risk is exactly the apps Roman lives in (Chromium/Electron). A Swift CLI measures it in his apps first; the gate parks the epic if fewer than half the apps, or fewer than two of Slack/Chrome/VS Code, report something usable | Roman |
| 49 | 2026-11-25 | Card goes 8 pt below the selection, flips above when there's no room; 50 ms AX budget | Below keeps the line you just wrote visible above the card, the way inline hints sit. 50 ms rather than the 200 ms first planned, because the card shows in 3 ms today and the guardrail is 300 ms; a slower app simply keeps the mouse placement | Claude |
| 50 | 2026-11-25 | D1 passes; Epic D goes on to D2 without the hand-checked rows | Roman asked to decide on what was measured. 5 of 7 apps give an anchor, including all three where he spends the day, and every answer is fast. Accepted risks: no rect was seen drawn (D2's first guardrail will show a wrong one immediately, at no cost beyond a misplaced card), and the Electron switch's side effects are judged in daily use instead of up front | Claude |
| 51 | 2026-11-25 | The AX lookup is Rust on `objc2-application-services`, not a Swift shim — reverses the approach in #9 | #9 weighed ~120 lines of hand-written unsafe FFI against 15 lines of Swift. The probe showed the real job is a dozen calls plus a tree walk, and `objc2-application-services` wraps them with types, in the same `objc2` family the app already depends on. No Swift toolchain step in the build or CI | Claude |
| 52 | 2026-11-25 | `AXManualAccessibility` is set on every app as it activates; `AXEnhancedUserInterface` only on Chromium browsers | Electron and Chromium build their tree on request and need 1–2 s, so asking at the hotkey is too late. Electron's switch is a no-op elsewhere. Chromium ignores it and needs `AXEnhancedUserInterface`, which has a reputation for odd window animations in native apps, so it goes to a fixed list of Chromium bundle ids only. Without it Chrome gave no anchor in the D2 check; with it, the selection rect in 5 ms | Claude |
| 53 | 2026-11-25 | The critique prompt is compiled into the app; `system_prompt_path` becomes an optional override — refines #23 | A fresh install wrote `system_prompt_path: ""`, loaded an empty prompt, and every ⌥⌘E failed with "system prompt is empty" (issue #3); only a repo checkout made it work. Same pattern as the translate prompt (#43): empty or unreadable path → the bundled `prompts/critique.md`. Pointing the path at a checkout still hot-reloads, so tuning works as before | Claude |
| 54 | 2026-12-20 | The translation card selects and copies: a Copy button for the translation alone, and ⌘C on a selection in the card. Reverses the `user-select: none` half of the ghostwriter mitigation, for translation only | Roman couldn't take anything away from the card and asked for both. The button leaves the notes out because they are for reading, not for pasting. The critique card stays unselectable: #1 and #18 still bind it. redpen now writes the pasteboard, but only on an explicit copy; there is still no paste path | Roman |
| 55 | 2026-12-20 | ⌘C reaches the card by a hotkey grab held only while the card is up with a selection, like Esc (#36) | The panel is never key (B1), so selection alone was useless: ⌘C went to the app underneath, and a quick second press started a new translation. Making the panel key on click would undo B1. Holding the grab only while there is a selection keeps every other ⌘C the app's, and visibility and selection share one lock so a late selection report cannot leave ⌘C grabbed with no card | Claude |
| 56 | 2026-12-21 | The webview gets a second tracking area, active always and owned by the webview, so `:hover` works in the card | WKWebView tracks the mouse only while its window is key unless legacy scrollbars are on (WebKit's `trackingAreaOptions()`, read in the source), and the panel is never key (B1), so no hover had ever fired. Feeding the webview the same mouse events from an always-on area is one call at conversion; forwarding the mouse from a global monitor to JS would have been a second hover system. Cursor shapes still don't change, since cursor updates need a key window | Claude |
| 57 | 2026-12-21 | Epic G: a keyboard-layout switcher inside redpen, to replace Caramba Switcher. In scope: automatic switching and a configurable convert key for the last word or a selection. Out: lone-Shift layout switching, typo autocorrect, ё restoration, paste without formatting. Used daily from the first build, no shadow mode | Caramba has bugs Roman can't fix and reports went unanswered (a shortcut read as a mistyped word; going quiet until relaunched). He uses only the two features in scope, and wants bugs fixed as they appear rather than proven first in a silent mode | Roman |
| 58 | 2026-12-21 | The switcher may replace text: a narrow exception to #1, for Epic G only | It re-enters keys the user just typed in the wrong layout, as the same keys, and never changes wording; G3.1 adds a paste for converting a selection. The critique and the translation keep #1 and #18 unchanged. Raised with Roman before he picked the approach | Roman |
| 59 | 2026-12-21 | The switcher is an active `CGEventTap` inside redpen, not a helper process or an input method | Roman chose it from the three. A helper would need its own Accessibility grant, which ad-hoc updates reset; an input method would replace his U.S./Russian layouts in the menu, needs a separate Swift bundle and is several times the work. Inside redpen it shares the grant and the stack; the cost is that a bad callback stalls typing, which G2's rules and guardrails are about | Roman |
| 60 | 2026-12-21 | Caramba's downloaded rules file is not decrypted or used | Roman asked whether it could be. It is signed and apparently encrypted: decrypting it means getting around a protection measure on the vendor's core asset, which anti-circumvention law covers even for personal use, and this repo is public. It would also break whenever they change the key or format | Claude |
| 61 | 2026-12-21 | Detector v1: macOS `NSSpellChecker` both ways, fix only at a word boundary | No dictionaries to ship or license. Checked on Roman's Mac: `en` and `ru` are present and tell "ghbdtn"/"привет" and "git"/"пше" apart. Boundary-only because daily use starts on day one, and a miss costs one key press while a wrong switch costs trust. G1 measures it before G2 builds on it | Claude |
| 62 | 2026-12-21 | The convert key right after an auto-fix undoes it and adds the word to the exceptions without asking; learned exceptions go to their own file, not config.json | Caramba asks in a popup; a prompt mid-typing is friction, and a wrong entry is one line to delete. config.json is hand-edited strict JSON and is not rewritten by code | Claude |
| 63 | 2026-12-21 | Act only when the focused element is an editable text field; any ⌘/⌃ chord clears the buffer; a watchdog keeps the tap alive and the tray names any quiet state | Bug 1 comes from reading keys with no idea where they go: Caramba never asks Accessibility. Bug 2 is a switcher that goes quiet and stays quiet. The AX check is cached off the tap thread so the callback never waits on another app | Claude |
| 64 | 2026-12-21 | Bug 1 is Mimestream's single-letter Gmail shortcuts (`e` again and again); Telegram's missing focus is to be solved by trying, with `trust` as the fallback; Ghostty gets the convert key only | Roman's answers to the builder check. The Mimestream case is what the text-field check (#63) exists for, and a repeated-letter filter backs it up inside text fields. Telegram matters most for Russian typing, so a dead switcher there is not acceptable without a try. In Ghostty, manual-only is enough for him | Roman |
| 65 | 2026-12-21 | Detector: the other reading also counts as a word with a capital first letter (3+ letters, other reading only), and a reading with no vowel is never a word | The G1.3 probe: the checker rejects lowercase names, which were most misses (English catches 93.6% → 98.9%), and it accepts consonant runs like "vdl" and "cd", which made lowercase "мвд" and "св" switch (Russian false switches 9 → 2). Not on the typed reading, and not for two letters: the checkers accept any capitalised pair and odd triples like "Еру", which would keep "the" typed on the Russian layout | Claude |
| 66 | 2026-12-21 | The tap runs on its own thread; only the layout switch hops to the main thread, and the callback waits for it at most 250 ms | Text Input Sources abort off the main thread (G1.1), so something has to hop. Putting the whole tap on the main run loop would stall typing in every app whenever redpen's main thread is busy; this way only a fix can wait on it, and a late switch is cancelled rather than applied after the fix was given up | Claude |
| 67 | 2026-12-21 | The layout of a key is the main thread's record of the current layout, cross-checked against the event's character; a disagreement untracks the key | The record lags a Caps Lock switch by a notification; the event's character at HID level is untested. Acting on either alone could read a correct Russian word as typed in Latin and "fix" it. Disagreements are logged, so the first day of use says which one to trust | Claude |
| 68 | 2026-12-22 | The layout record listens through `CFNotificationCenter` with deliver-immediately, and heals itself: a disagreement has main read the layout again, and the rest of that word is skipped. Amends #67 | #67's record came from `NSDistributedNotificationCenter`'s block API, which AppKit holds back while the app is inactive after it has once been active, and a menu-bar app is inactive almost always. Reproduced in a test app: 0 of 3 notifications with the block API, delivered with the CF one, on the main thread. The self-heal costs one word after a missed change instead of every word until the tray is opened | Claude |
| 69 | 2026-12-22 | Four symbol pairs on the Cyrillic layout are fixed at once, at the second key, and the layout stays: `ЭЭ` → `""`, `-Ю` → `->`, `=Ю` → `=>`, `Б-` → `<-` | Roman asked for the first two and added the other two. None is Russian outside rare all-caps (`ЭЭГ`) and `Б-г`, and the convert key takes one back. The layout stays because quotes and arrows sit inside Russian text as often as English, and the next word is fixed anyway if it was meant in English | Roman |
| 70 | 2026-12-22 | The switcher's diagnostics go to `switcher-debug.log`; disagreements without the character and rate-limited, held-back fixes with their words | The installed app's stdout goes nowhere, so the misses Roman reports can't be explained. The journal already holds the words of fixes, so a held-back fix may too; a disagreement line for every key would be a log of everything typed | Roman |
| 71 | 2026-12-28 | When the layout record and the event's character disagree, the character wins; shortcuts are not compared at all; a word typed in two layouts is dropped whole, until a boundary or until it is deleted. Reverses #67 and the skipping in #68 | Four days of Roman's debug log: seven long runs of disagreement (up to 27 letters), each starting 0–3 s after redpen's own switch, with macOS reporting the new layout and keys arriving in the old one. A known macOS bug with `TISSelectInputSource` (macism and Kawa document it), cleared by changing the window or field, which is what Roman saw. Every word in such a run was dropped. Trusting the character is safe even if it is the wrong one: the screen then already shows what a fix would type. macism's workaround, a window that takes focus for 150 ms, would break Epic B's guarantee. The remaining disagreements were ⌘ shortcuts: with ⌘ the Russian layout gives Latin characters, and since 0.1.7 that dropped the next word | Claude |
| 72 | 2026-12-28 | `Ж`, `ю`, `б` between two digits on the Cyrillic layout become `:`, `.`, `,`, at the digit after; the layout stays; no check that it is a time | Roman asked for `10Ж30`, and took `ю` and `б` along. Waiting for the digit keeps `10Ж` (a class, a flat) as typed. A time sits inside Russian text and digits are the same on both layouts, so there is nothing to switch for. Without a time check it also covers scores, ratios, decimals and addresses. Known cost: an article number like `12б5` with a lowercase letter, which the convert key takes back | Roman |
| 73 | 2026-12-28 | Frequency overrules spelling at two thresholds, 10 times to fix a misspelling people write and 100 times to change a real word; only the words where that matters are shipped | Roman's journal (94 fixes) had four wrong ones, three of them typos or fragments that macOS's checker reads as rare Russian words. Learning can't help there: the next typo is a different one. The full lists are 16 MB; the table is 38 KB, readable, and CC BY-SA 4.0 with attribution in the file and the README. Closes the open question on ties | Roman |
| 74 | 2026-12-28 | Learned words go to config.json, both ways; no personal vocabulary. Reverses the "own file" half of #62 | Roman asked for one file. The risk was code writing over hand-edited settings with the API key in them, so the write touches two lists, keeps order, unknown keys, links and permissions, goes through a rename, and does nothing to a file that doesn't parse. Counting everything typed would decide better and would be a file of the user's words, so no. Learning from a fix erased and retyped is left out: the journal has no case of it | Roman |
| 75 | 2026-12-28 | A Chromium app is told by the renderer helper inside its framework, not by a list of bundle ids. Amends #52 | The ChatGPT app is now Chromium under its own name (`com.openai.codex`), was not on the list, never got `AXEnhancedUserInterface`, named no focused element, and so nothing was fixed there (Roman, 0.1.9). With the attribute set it exposes its message box as an `AXTextArea`. Of the apps on Roman's Mac the rule matches Brave, Chrome and ChatGPT, and none of the 28 Electron ones, which have their own switch | Claude |

---

## 7. Open questions

- [ ] Final app name — `redpen` is a working title
- [x] ~~Repo public or private~~ → public, decision #34
- [x] ~~Default model string for the config template~~ → `claude-sonnet-5`, decision #25 (reverses #15)
- [ ] Distribute signed+notarized builds, or personal-use-only from source?
- [ ] Default hotkey — `⌥⌘E` assumed, unverified against Roman's existing bindings
- [x] Switcher: break ties by word frequency when both readings are words? Yes, G2.11 (#73). her/рук and ye/ну stay as typed: 36 and 54 times, under the threshold.
- [ ] API key sits in plaintext in `config.json` — accept for v1, or move to Keychain? Interacts with repo visibility and with the hot-reload-in-an-editor workflow (decision #8)

---

## How to Update This Document

This spec is the source of truth for the build. Keep it current as work happens:

- **Status markers.** Update a step's status in its tracker table as you go: 🔲 → 🔄 → ✅. Use ⏸️ for blocked (note why in Notes) and ❌ for cut (leave the row; the strikethrough of history is useful).
- **Current focus.** Keep the pointer at the top aimed at the next actionable 🔲 step. Update it the moment you finish a step or cross a phase boundary — a stale pointer is worse than none, since it sends the next reader to the wrong place.
- **Guardrails.** When you hit a phase boundary, fill the **Actual outcome** column with what really happened and set the guardrail status. Don't advance to the next phase until its entry guardrails pass — or log a decision explaining why you're proceeding anyway.
- **Decisions.** Any non-trivial choice made during the build gets a new row in the Decision Log (§6). It's append-only — reversals are new rows, not edits. If the choice changes the architecture, also update the Technical Decisions snapshot (§2).
- **Spec changes.** Structural changes (new epic, re-scoped phase) get a Changelog row at the top. Keep the executive summary honest if the project's shape shifts.
- **Open questions.** When one resolves, strike it from §7 and log the decision in §6.
