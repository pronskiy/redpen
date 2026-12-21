//! Epic G: the keyboard-layout switcher.
//!
//! G1 is the detector probe: `layout` turns the keys of a word into text in either layout,
//! `detect` decides whether the word was typed in the wrong one, and `spell` answers that
//! question with macOS's own spell checker. Nothing here touches the keystroke stream yet.

pub mod detect;
pub mod keys;
pub mod layout;
#[cfg(target_os = "macos")]
pub mod spell;
