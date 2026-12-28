# Manual test matrix — capture (SPEC step A1.4)

`capture.rs` cannot be tested in CI: it needs a real pasteboard, real Accessibility
permission, and a real app to steal a selection from. The unit tests in `capture.rs` cover
the *algorithm* against a mock. **This file covers reality, and it is the test artifact.**

Run it with the app up (`npm run tauri dev`) and the log tailing:

```sh
tail -f /tmp/redpen-dev.log | grep --line-buffered redpen
```

Select text, press ⌥⌘E, and record what the log printed.

> **Re-run this whole file after every Tauri or plugin bump**, and any time macOS revokes
> Accessibility permission — which it does on every rebuild unless the build was signed
> with the dev certificate (see README, "The permission annoyance").

Date run: **2026-08-26** · Build: `ec2e33c` (dev) · Run by: **Roman**

## 1. Capture matrix — guardrail A1

Does a selection get captured at all, and does the text come back intact?

| App | Where exactly | Captured? | Text intact? | Notes |
|-----|---------------|-----------|--------------|-------|
| Slack | a message in a channel | ✅ | 🔲 | Electron — the case AX capture fails on, decision #4 |
| Chrome | a GitHub comment textarea | ✅ | 🔲 | |
| Telegram | a chat message | ✅ | 🔲 | |
| Mail.app | a draft body | ✅ | 🔲 | native AppKit control |
| VS Code | an open editor buffer | ✅ | 🔲 | Electron again, different text model |

Worth also noting: multi-line selections, text with emoji, and text with curly quotes —
the corpus is full of all three. Fixtures are in `docs/capture-fixtures/`: open one in any
editor, select all, press ⌥⌘E. The log prints a character count, so compare it against
`wc -m` on the file.

| Edge case | Result | Notes |
|-----------|--------|-------|
| Multi-line selection | ✅ | newlines preserved? |
| Emoji / non-ASCII | ✅ | char count in the log should look sane |
| Very long selection (~5k chars) | ✅ | any lag? |
| Nothing selected | ✅ | expect a clean `nothing was copied` |

**Keyboard layout matters, and the unit tests cannot see it.** `send_copy()` is injected as a
closure in the capture tests, so the keystroke itself is never exercised there — a layout bug
passes every test and fails every real use (decision #27).

| Layout active when pressing ⌥⌘E | Result | Notes |
|---------------------------------|--------|-------|
| U.S. / Latin | 🔲 | |
| Russian (ЙЦУКЕН) | 🔲 | the case that produced ⌘A "select all" before the keycode fix |
| Any other non-Latin layout you use | 🔲 | |

## 2. Clipboard integrity — guardrail A1

The truce with clipboard managers. Method: copy a canary, capture something else, paste.

Run `scripts/clipboard-check.sh [text|image|rtf]` — it seeds a canary, waits while you
capture, then tells you whether the canary survived.

| Check | Result | Notes |
|-------|--------|-------|
| Plain text clipboard survives a capture | ✅ | `scripts/clipboard-check.sh text` |
| **Image** clipboard survives a capture | ✅ | `scripts/clipboard-check.sh image` — an image seeds 9 pasteboard types, all restored |
| Rich text / RTF survives | ✅ | `scripts/clipboard-check.sh rtf` |
| No fight with Raycast clipboard history | ✅ | history should not fill with captured selections |
| No fight with Maccy | ✅ | if installed |

If a clipboard manager *is* running, the expected behaviour is that redpen **skips** the
restore rather than fighting it — `changeCount != before + 1`. A clipboard that does *not*
come back with a manager running is not necessarily a bug; check the history app first.

## 3. Secure input — guardrail A1

macOS blocks synthetic keystrokes while secure input is active. This must fail *fast and
politely*, never hang.

| Check | Result | Notes |
|-------|--------|-------|
| In a password field, ⌥⌘E returns within ~2s | ✅ | expect `nothing was copied (secure input, or no selection)` |
| No hang, no beachball | ✅ | capture runs off the hotkey thread |
| No crash | ✅ | |
| App still works normally afterwards | ✅ | press ⌥⌘E on real text again |

## 4. Permission behaviour

| Check | Result | Notes |
|-------|--------|-------|
| Without Accessibility permission, the error names the fix | ✅ | verified 2026-08-26: `could not send ⌘C: the application does not have the permission to simulate input (check Accessibility permission)` |
| After granting, capture works without a restart | ✅ | verified 2026-08-26 |
| After an ad-hoc rebuild, permission state | ✅ | expected to reset; record what actually happens |
| After a rebuild signed by `scripts/dev-cert.sh`, permission state | ✅ | verified 2026-09-09: cdhash `86e882a7` → `444f628b` → `86e882a7` across two rebuild-and-reinstall cycles, grant held, System Settings never touched |

## 5. Updates — tray "Check for Updates…"

`tauri-plugin-updater` cannot be tested in CI either: it needs a real signed bundle, a real
release endpoint, and a real macOS Accessibility grant to lose. The check path can be
exercised now; the install path cannot be trusted until there is a Developer ID.

The endpoint is `update_endpoint` in `config.json` and hot-reloads, so each row below is
just an edit and a click on the tray item — no rebuild.

| Check | Result | Notes |
|-------|--------|-------|
| `update_endpoint` empty → panel says checks are off | 🔲 | must not look like a network error |
| Garbage URL (`"not a url"`) → panel names it | 🔲 | parse failure, not a hang |
| Unreachable host → panel shows the failure | 🔲 | should not sit on "Checking…" forever |
| Valid endpoint, same version → "You're up to date" | 🔲 | names the running version |
| Valid endpoint, newer version → "Update available" | 🔲 | version, notes, Install button |
| Unsigned build → Accessibility warning shown | 🔲 | expected in dev; this is the whole point of the warning |
| Panel dismisses with Esc mid-check | 🔲 | no crash, no orphaned request |

**The install path is the one that can quietly break capture.** After the first real
update, re-run §1 (capture matrix) and §4 (permission behaviour) before trusting it:

| Check | Result | Notes |
|-------|--------|-------|
| Developer ID signed build → no warning shown | 🔲 | needs a $99/yr identity; blocked until then |
| Install and restart replaces the bundle | 🔲 | |
| Accessibility grant survives the update | 🔲 | **the acceptance test.** Fails on any unsigned build, by design |
| ⌥⌘E still captures after the update | 🔲 | if this fails, the grant was revoked |

## 6. Translate on double ⌘C — Epic F guardrails

Scripted: `scripts/translate-guardrails.py` drives TextEdit, Safari, VS Code, Slack and
Terminal with System Events and reads the dev log. It needs Accessibility for whatever runs
it, and never presses Return, so the Slack draft it pastes is never sent.

```sh
npm run tauri dev > /tmp/redpen-dev.log 2>&1 &
scripts/translate-guardrails.py /tmp/redpen-dev.log         # F1: triggers across apps
scripts/translate-guardrails.py /tmp/redpen-dev.log --f2    # F2: speed, abort, replace
```

**Before running, make sure nothing holds secure input** — Terminal with Secure Keyboard
Entry on does, even from the background, and then the monitor sees no keys at all:

```sh
ioreg -l -w 0 | grep -o '"kCGSSessionSecureInputPID"=[0-9]*'   # empty is good
```

Focus is the script's weak spot. A miss whose log line shows a translated URL (Safari's
address bar got the ⌘A) or "no text was copied" (an empty VS Code editor) is the script's
fault; rerun or check that app by hand.

Date run: **2026-11-25** · Run by: **Claude**, scripted

| Check | Result | Notes |
|---|---|---|
| 50 single ⌘C → no translation | ✅ | 0 from 150 over 3 runs |
| Double ⌘C triggers: TextEdit, Safari, VS Code, Slack | ✅ | each passed; misses traced to script focus |
| Double ⌘C with the Russian layout | ✅ | TextEdit, Safari; the keycode is layout-independent (decision #27) |
| Double ⌘C in Terminal | ❌ accepted | Secure Keyboard Entry on; decision #45 |
| 10 × ⌥⌘E → no translation | ✅ | 30/30 critiques, 0 translations; the capture retry never fired |
| ⌘C / ⌘V still work | ✅ | round-tripped in every app |
| Speed: second ⌘C → first token | ✅ | p50 758 ms, n=10 (562–1331) |
| Esc mid-stream | ✅ | request aborted, no `translation done` |
| Double ⌘C over a streaming critique | ✅ | critique aborted, translation shown |

### Copy from the card — Phase F3

By hand, in the app. Run 2026-12-20 by **Roman** in `tauri dev`: reported as working, without per-check detail; the critique check was not on his list. The card never becomes key, so these are the checks a
browser render can't make.

| Check | Result | Notes |
|---|---|---|
| Drag in a translation card selects; the source app keeps focus; the card stays up | ✅ | |
| Select in the card, ⌘C, ⌘V in the source app → the selected words | ✅ | not the app's own selection, and no new translation |
| Card dismissed → ⌘C copies in the app again | ✅ | Esc and click outside |
| Copy button, then ⌘V → the translation alone, no notes | ✅ | |
| Drag in a critique card selects nothing | 🔲 | |
| Pointer over the Copy icon → hover plate, source app keeps focus | 🔲 | always-on tracking area, decision #56 |

## Outcome

Fill this in before advancing to Phase A2, and copy the verdict into the
**Exit guardrails — Phase A1 → A2** table in `SPEC.md`.

- Capture matrix: **5 / 5 apps**
- Clipboard integrity: **pass** (text, image, RTF; no fight with clipboard history)
- Secure input: **pass** — clean timeout, no hang, no crash
- Blocking problems found: **none**

Guardrail A1 → A2 is green. Recorded in `SPEC.md`.

## Layout switcher — Phase G2

The checks are the G2 exit guardrails in `SPEC.md` (Epic G). Turn on **Layout Switcher** in
the menu bar first. The switcher's notes go to
`~/Library/Application Support/redpen/switcher-debug.log` (and the `tauri dev` output): one
`focus in <bundle id>` line per app, which is what the Telegram probe needs, any `layout
disagreement` lines, and `held back` lines for a fix the text-field check stopped. Every fix,
symbol pair, convert and undo is in `switcher.log` in the same folder.

Symbol pairs, on the Russian layout in a text field:

1. Type `ЭЭ` (Shift+' twice) → `""` appears at the second key, the layout stays Russian.
2. Type `-Ю`, `=Ю`, `Б-` → `->`, `=>`, `<-`.
3. Type `ЭЭ`, then press the convert key → `ЭЭ` again.
4. Type `кто-то ` on Russian → nothing changes, and no `layout disagreement` line for the hyphen.
5. On U.S., type `""` and `->` → nothing changes.
6. On Russian type `10Ж30`, `3ю5`, `3б5` → `10:30`, `3.5`, `3,5`, each at the digit after the
   letter; the layout stays Russian. `10Ж30Ж15` → `10:30:15`.
7. `10Ж ` and `10ж30` → nothing changes. `10Ж3`, then the convert key → `10Ж3` again.

Words that used to be dropped (0.1.7–0.1.8):

1. On the Russian layout press ⌘C or ⌘V, then type `руддщ ` → `hello `.
2. Type two letters, switch the layout by hand, type one more, delete all three, type a word in
   the wrong layout → fixed.
3. Type fast and mix languages for a day. After a `layout disagreement` line in the debug log the
   words that follow are still fixed (`switcher.log` shows them).

Learning (`~/Library/Application Support/redpen/config.json`, open it alongside):

1. Type `ЗК ` on Russian, press the convert key → `PR `, and `"зк"` is in `switcher_always`. Type
   `ЗК ` on Russian again → fixed without the key.
2. Press the convert key right after that fix → `ЗК ` stays, and `"зк"` has moved to
   `switcher_exceptions`.
3. Convert `кун ` (a real word) by hand → nothing in config.json yet; again → `switcher_always`.
4. Convert a word, press the key again at once → as typed, nothing learned.
5. The API key and the other settings are as they were, in the same order.
6. Break config.json (a stray comma), take a fix back → the file is untouched, the word is left
   alone until quit, and `switcher-debug.log` says why.

Frequency: `ey ` and `firt ` on U.S. stay; `рун ` and `туче ` on Russian → `hey `, `next `.
