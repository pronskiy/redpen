<h1 align="center">
  <img src="src-tauri/icons/128x128.png" width="88" alt="">
  <br>
  redpen
</h1>

<p align="center">
  A macOS menu-bar app that <strong>critiques</strong> your English instead of correcting it.
</p>

<p align="center">
  <img src="docs/screenshot.png" width="536" alt="Redpen's card: two notes, one missing article and one preposition calque, each fix written in green above the line">
</p>

Select text anywhere, press <kbd>⌥⌘E</kbd>, and a small card tells you what sounds off and
why. It never inserts, replaces, or pastes anything.

AI apps that rewrite for you don't teach you anything — you copy, paste, and make the same
mistake the next day. Redpen makes you retype the line, and tells you why it was wrong.

What it flags is **foreignness**. "I have a possibility to join tomorrow" breaks no grammar
rule and is instantly non-native; that gap is the product. A spellchecker already caught
everything else.

## Install

Download the latest `.dmg` from [**Releases**](https://github.com/pronskiy/redpen/releases/latest)
and drag redpen to Applications.

Builds are not notarized yet, so macOS blocks the first launch. Right-click the app →
**Open** → **Open**, or clear the quarantine flag yourself:

```sh
xattr -dr com.apple.quarantine /Applications/redpen.app
```

Redpen lives in the menu bar. There is no Dock icon and no window — look for the mark in
the status bar.

### Two things it needs before it works

**An Anthropic API key.** On first launch redpen writes
`~/Library/Application Support/redpen/config.json` (mode 600) and tells you where it is.
Put your key in the `api_key` field.

**Accessibility permission.** Redpen copies your selection by pressing ⌘C for you, and
macOS only allows that with Accessibility permission. The app asks on first launch and
gives you a button that opens the right settings pane.

## Using it

| | |
|---|---|
| <kbd>⌥⌘E</kbd> | critique whatever is selected |
| <kbd>⌘C</kbd> <kbd>⌘C</kbd> | translate whatever is selected: English into Russian, anything else into English |
| <kbd>⌘C</kbd> in the card | copy what you selected in a translation; **Copy** under it takes the whole translation without the notes |
| <kbd>Esc</kbd> | dismiss the card and abort the request — that press doesn't reach the app you're in |
| <kbd>⇧</kbd> <kbd>⇧</kbd> | with **Layout Switcher** on: flip the word you're typing (or the last one) to the other layout; right after an auto-fix, take it back |

**Layout Switcher** (menu bar, off by default) fixes a word typed in the wrong keyboard
layout when you finish it: `ghbdtn ` becomes `привет `. It needs one Latin and one Cyrillic
layout enabled, works only in text fields, and leaves shortcuts alone. On the Russian layout
four symbol pairs are fixed as soon as you type them: `ЭЭ` → `""`, `-Ю` → `->`, `=Ю` → `=>`,
`Б-` → `<-`; so is a separator between two digits: `10Ж30` → `10:30`, `3ю5` → `3.5`, `3б5` →
`3,5`. It learns from the convert key: a fix you take back is not made again, a word you
convert by hand is fixed for you next time; both lists are in config.json. Every fix is logged to `switcher.log` next to config.json, and the switcher's own
notes (what it held back and why) to `switcher-debug.log`; the convert key and per-app modes
are in `config.example.jsonc`. Which of two real words you meant is settled by frequency, from
[wordfreq](https://github.com/rspeer/wordfreq) by Robyn Speer:
[`switcher-ties.tsv`](src-tauri/data/switcher-ties.tsv) is derived from its data and is under
CC BY-SA 4.0.

The card never takes keyboard focus, so your cursor stays exactly where it was — you can
read the note and keep typing in the app you were already in.

Your clipboard is put back the way it was afterwards. If a clipboard manager is running,
redpen skips the restore and leaves your history to it.

## Configuring

Everything lives in `~/Library/Application Support/redpen/config.json`, and edits apply
**live** — save the file and the running app picks them up. No restart.

| Field | What it does |
|---|---|
| `api_key` | Your Anthropic API key |
| `model` | Which model critiques the text |
| `effort` | How hard it thinks — `low`, `medium`, `high`, `xhigh`, `max`. Trades speed for depth |
| `hotkey` | Defaults to `Alt+Cmd+E`; rebinds live |
| `font_size` | Base size for the card, in points — everything scales off it |
| `correction_style` | How a fix is drawn in your line: `pen` (default) writes it above the struck words, `inline` puts it right after them, `tinted` does the same on a coloured background |
| `system_prompt_path` | Optional. Your own critique prompt, to change what gets flagged. Empty uses the built-in one |
| `translate_model`, `translate_effort` | Model and effort for translation (⌘C ⌘C). Default `claude-sonnet-5` at `low` |
| `translate_prompt_path` | Your own translation prompt. Empty uses the built-in one |
| `update_endpoint` | Where update checks look. Empty turns checks off |
| `base_url` | For an API-compatible proxy |

`config.example.jsonc` documents every field with comments. It is **documentation only** —
the live config has to be strict JSON.

## Updates

Menu bar icon → **Check for Updates…**

Releases are signed with a certificate, which is what lets your Accessibility permission
survive the update — macOS ties the grant to the certificate rather than to the binary, and
the certificate is the same one every release. If you are running a build that lacks it, the
card says so before offering to install, because then replacing the binary does revoke the
permission and capture stops working until you grant it again.

---

# Development

```sh
npm install
npm run tauri dev
```

macOS only. The app is a Tauri shell: Rust for capture, the API call, and the panel;
a small TypeScript webview for the card.

## Layout

```
prompts/critique.md    the system prompt — the actual product
evals/run.sh           prompt × corpus → rating sheet (bash + curl, no Rust)
docs/corpus/           real texts to test the prompt against; gitignored, stays local
scripts/               icon build, clipboard check, signing identities, macOS build
src-tauri/             the Rust app
src/, index.html       the webview
```

## Working on the prompt

Prompt quality *is* the product, so it has its own harness that needs no Rust toolchain and
no app — just the same `config.json` the app reads, so a key or a model is set in one place.

```sh
evals/run.sh -n                            # show what it sees, spend nothing
evals/run.sh                               # run the prompt across the corpus
evals/run.sh -e medium -p prompts/v2.md    # sweep effort, try a variant
```

## Tests

```sh
cargo test --manifest-path src-tauri/Cargo.toml    # Rust unit tests
npx tsc --noEmit                                   # typecheck the webview
```

`docs/manual-tests.md` covers what CI cannot reach: real pasteboards, real Accessibility
permission, and real apps to steal a selection from.

## The permission annoyance

macOS keys the Accessibility grant to the app's *designated requirement*, and what sits in
that requirement depends on how the app is signed. With no certificate — ad-hoc, which is
what a plain `tauri build` produces — the requirement is the binary hash, so the next build
stops matching and the simulated ⌘C goes quiet. Sign with a certificate and the requirement
moves onto the certificate, which does not change between builds. (Releases get this from
CI; locally it is on you.)

```sh
scripts/dev-cert.sh       # once: a self-signed code-signing identity
scripts/build-macos.sh    # build with it, in place of `npm run tauri build`
```

That is not an Apple identity and buys nothing on anyone else's machine — it only stops
your own rebuilds from revoking your own grant.

**`tauri dev` proves nothing here.** A dev build runs as a child of your terminal or IDE,
and macOS attributes the Accessibility check to that parent, so it inherits whatever grant
PhpStorm or Terminal already holds and reports itself trusted without ever having a grant
of its own. The built app is its own responsible process and gets no such help. Test
permission behaviour against a real bundle.

When a grant does break, toggling the checkbox off and on will not fix it — macOS updates
the existing row without recomputing its requirement. Delete the row with **−** and re-add
the app, or:

```sh
tccutil reset Accessibility com.pronskiy.redpen
```

## Releasing

CI runs the tests on every push and pull request. Pushing a `v*` tag builds a signed,
universal binary and opens a draft release; the update endpoint stays dark until you
publish it.

Bump the version in `tauri.conf.json`, `package.json` and `Cargo.toml` together — the
release workflow refuses a tag that disagrees with any of them. `package-lock.json` and
`Cargo.lock` carry the version too, and `npm ci` fails on a lockfile that disagrees.

Releases are signed with the certificate in the `MACOS_CERT_P12` / `MACOS_CERT_PASSWORD`
secrets, made once by `scripts/release-cert.sh`. **Never regenerate it without meaning to**:
the designated requirement names that certificate, so a new one makes every existing user
re-grant Accessibility. Without the secrets the build still succeeds, ad-hoc, with a warning
in the log. None of this is Apple signing — Gatekeeper still blocks a first launch, which is
what the install instructions at the top are for.
