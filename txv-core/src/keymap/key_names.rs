//! Names of the keys that are not a single character.
//!
//! The first name of each key is the one printed; the others are accepted
//! when parsing. Matching ignores case.

use crate::event::KeyCode;

/// (names, key): the first name is canonical.
const NAMED_KEYS: &[(&[&str], KeyCode)] = &[
    (&["Enter", "Return", "Ret", "CR"], KeyCode::Enter),
    (&["Esc", "Escape"], KeyCode::Esc),
    (&["Tab"], KeyCode::Tab),
    (&["BackTab"], KeyCode::BackTab),
    (&["Backspace", "BS", "BkSp"], KeyCode::Backspace),
    (&["Delete", "Del"], KeyCode::Delete),
    (&["Left"], KeyCode::Left),
    (&["Right"], KeyCode::Right),
    (&["Up"], KeyCode::Up),
    (&["Down"], KeyCode::Down),
    (&["Home"], KeyCode::Home),
    (&["End"], KeyCode::End),
    (&["PageUp", "PgUp", "Prior"], KeyCode::PageUp),
    (&["PageDown", "PgDn", "PgDown", "Next"], KeyCode::PageDown),
    (&["Insert", "Ins"], KeyCode::Insert),
    (&["Space", "Spc"], KeyCode::Char(' ')),
];

/// Highest function key number accepted.
const MAX_F_KEY: u8 = 24;

/// The key with this name (any case), e.g. `pgup`, `F5`, `space`.
pub(super) fn key_by_name(name: &str) -> Option<KeyCode> {
    for (names, code) in NAMED_KEYS {
        if names.iter().any(|n| n.eq_ignore_ascii_case(name)) {
            return Some(*code);
        }
    }
    function_key(name)
}

fn function_key(name: &str) -> Option<KeyCode> {
    let digits = name.strip_prefix('F').or_else(|| name.strip_prefix('f'))?;
    let n = digits.parse::<u8>().ok()?;
    if (1..=MAX_F_KEY).contains(&n) {
        Some(KeyCode::F(n))
    } else {
        None
    }
}

/// The printed name of a key: `Enter`, `F5`, `Space`, or the character.
pub(super) fn key_name(code: KeyCode) -> String {
    if let KeyCode::F(n) = code {
        return format!("F{n}");
    }
    for (names, named) in NAMED_KEYS {
        if let (true, Some(first)) = (*named == code, names.first()) {
            return first.to_string();
        }
    }
    match code {
        KeyCode::Char(c) => c.to_string(),
        _ => format!("{code:?}"),
    }
}
