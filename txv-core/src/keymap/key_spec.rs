//! One key as text: parse every common spelling, print one.
//!
//! Accepted: `C-x`, `Ctrl-x`, `ctrl+x`, `^x`, `M-x`, `Alt-x`, `Meta+x`,
//! `S-Up`, `Shift+Up`, combinations (`C-S-Up`, `Ctrl+Alt+-`), named keys
//! in any case (`pgup`, `ESC`, `F5`, `Space`) and single characters (`G`,
//! `-`, `+`). Printed: `C-`, `M-`, `S-` followed by the key name.
//!
//! Keys are normalized so that a spec and a key event compare equal:
//! shift is part of the character (`S-g` is `G`), and `S-Tab` is `BackTab`.

use crate::event::{KeyCode, KeyEvent, KeyMod};

use super::bind_error::BindError;
use super::key_names::{key_by_name, key_name};

/// Parse one key, e.g. `C-x`, `ctrl+Up`, `F5`, `G`.
pub fn parse_key(spec: &str) -> Result<KeyEvent, BindError> {
    let spec = spec.trim();
    if spec.is_empty() {
        return Err(BindError::BadKey(String::from("(empty)")));
    }
    if let Some(key) = parse_caret(spec) {
        return Ok(key);
    }
    let mut mods = KeyMod::NONE;
    let mut rest = spec;
    while let Some((modifier, tail)) = split_modifier(rest) {
        mods = modifier(mods);
        rest = tail;
    }
    let code = parse_code(rest).ok_or_else(|| BindError::BadKey(spec.to_string()))?;
    Ok(normalize(KeyEvent::new(code, mods)))
}

/// `^x` is `C-x`.
fn parse_caret(spec: &str) -> Option<KeyEvent> {
    let mut chars = spec.chars();
    let (Some('^'), Some(c), None) = (chars.next(), chars.next(), chars.next()) else {
        return None;
    };
    Some(KeyEvent::new(KeyCode::Char(c.to_ascii_lowercase()), KeyMod::CTRL))
}

type ModFn = fn(KeyMod) -> KeyMod;

/// Split `Ctrl-rest` / `c+rest` into the modifier and the rest. The rest must
/// not be empty, so `-` and `C--` keep their `-` as the key.
fn split_modifier(spec: &str) -> Option<(ModFn, &str)> {
    let sep = spec.char_indices().skip(1).find(|(_, c)| *c == '-' || *c == '+')?.0;
    let tail = &spec[sep + 1..];
    if tail.is_empty() {
        return None;
    }
    Some((modifier_by_name(&spec[..sep])?, tail))
}

fn modifier_by_name(name: &str) -> Option<ModFn> {
    let lower = name.to_ascii_lowercase();
    match lower.as_str() {
        "c" | "ctrl" | "control" => Some(KeyMod::with_ctrl),
        "m" | "alt" | "meta" | "opt" | "option" => Some(KeyMod::with_alt),
        "s" | "shift" => Some(KeyMod::with_shift),
        _ => None,
    }
}

fn parse_code(name: &str) -> Option<KeyCode> {
    let mut chars = name.chars();
    if let (Some(c), None) = (chars.next(), chars.next()) {
        return Some(KeyCode::Char(c));
    }
    key_by_name(name)
}

/// The form keys are stored and compared in (see the module docs).
pub fn normalize(key: KeyEvent) -> KeyEvent {
    let mods = key.modifiers();
    if !mods.shift() {
        return key;
    }
    let unshifted = KeyMod::NONE;
    let unshifted = if mods.ctrl() {
        unshifted.with_ctrl()
    } else {
        unshifted
    };
    let unshifted = if mods.alt() {
        unshifted.with_alt()
    } else {
        unshifted
    };
    match key.code() {
        KeyCode::Char(c) => KeyEvent::new(KeyCode::Char(c.to_ascii_uppercase()), unshifted),
        KeyCode::Tab | KeyCode::BackTab => KeyEvent::new(KeyCode::BackTab, unshifted),
        _ => key,
    }
}

/// Print a key the one way: `C-x`, `M-S-Left`, `F5`, `G`.
pub fn format_key(key: &KeyEvent) -> String {
    let mods = key.modifiers();
    let mut text = String::new();
    if mods.ctrl() {
        text.push_str("C-");
    }
    if mods.alt() {
        text.push_str("M-");
    }
    if mods.shift() {
        text.push_str("S-");
    }
    text.push_str(&key_name(key.code()));
    text
}
