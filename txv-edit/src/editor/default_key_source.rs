//! `DefaultEditorKeys` — the built-in vi layout as an `EditorKeySource`.

use std::sync::LazyLock;

use txv_core::event::KeyEvent;
use txv_core::keymap::{KeyBindings, KeySeq, Lookup};

use super::default_keys::{INSERT_KEYS, NORMAL_KEYS, VISUAL_KEYS};
use super::key_source::{EditorKeyClass, EditorKeySource, EditorLookup};

/// The default tables, parsed once. A bad default is a bug: it is left out
/// and a test (`table` returns it) fails.
static TABLES: LazyLock<[KeyBindings<String>; 3]> =
    LazyLock::new(|| [table(NORMAL_KEYS).0, table(INSERT_KEYS).0, table(VISUAL_KEYS).0]);

/// Parse `(keys, action)` pairs into a table, and the pairs that failed.
pub fn table(keys: &[(&str, &str)]) -> (KeyBindings<String>, Vec<String>) {
    let mut t = KeyBindings::new();
    let mut errors = Vec::new();
    for (spec, action) in keys {
        let bound = KeySeq::parse(spec).and_then(|seq| t.bind(seq, action.to_string()));
        if let Err(e) = bound {
            errors.push(format!("{spec}: {e}"));
        }
    }
    (t, errors)
}

/// The built-in vi layout.
#[derive(Clone, Copy, Debug, Default)]
pub struct DefaultEditorKeys;

impl EditorKeySource for DefaultEditorKeys {
    fn lookup(&self, class: EditorKeyClass, keys: &[KeyEvent]) -> EditorLookup {
        let index = match class {
            EditorKeyClass::Normal => 0,
            EditorKeyClass::Insert => 1,
            EditorKeyClass::Visual => 2,
        };
        match TABLES.get(index).map(|t| t.lookup(keys)) {
            Some(Lookup::Action(name)) => EditorLookup::Action(name.clone()),
            Some(Lookup::Prefix) => EditorLookup::Prefix,
            _ => EditorLookup::None,
        }
    }
}
