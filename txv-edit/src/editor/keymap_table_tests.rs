// Marker for mcp-lint: #[cfg(test)]
//! The editor's keys are tables: the defaults are valid, and another
//! source (an application's live bindings) replaces them.

use std::sync::Arc;

use txv_core::event::{KeyCode, KeyEvent, KeyMod};

use super::action_table::{actions, find_action};
use super::command::Command;
use super::default_key_source::table;
use super::default_keys::{INSERT_KEYS, NORMAL_KEYS, VISUAL_KEYS};
use super::key_source::{EditorKeyClass, EditorKeySource, EditorLookup};
use super::keymap::{EditorMode, Keymap};
use super::keymap_table::TableKeymap;

fn key(c: char) -> KeyEvent {
    KeyEvent::new(KeyCode::Char(c), KeyMod::NONE)
}

#[test]
fn every_default_parses_and_names_an_action() {
    for keys in [NORMAL_KEYS, INSERT_KEYS, VISUAL_KEYS] {
        let (_, errors) = table(keys);
        assert!(errors.is_empty(), "{errors:?}");
        for (spec, action) in keys {
            assert!(find_action(action).is_some(), "{spec}: no action '{action}'");
        }
    }
    let mut names: Vec<&str> = actions().map(|(n, _, _)| *n).collect();
    let all = names.len();
    names.sort_unstable();
    names.dedup();
    assert_eq!(names.len(), all, "action names are unique");
}

/// Q deletes the line, `(` in insert mode is the application's.
#[derive(Debug)]
struct Custom;

impl EditorKeySource for Custom {
    fn lookup(&self, class: EditorKeyClass, keys: &[KeyEvent]) -> EditorLookup {
        match (class, keys) {
            (EditorKeyClass::Normal, [k]) if *k == key('Q') => EditorLookup::Action("delete-line".into()),
            (EditorKeyClass::Normal, [k]) if *k == key('z') => EditorLookup::Prefix,
            (EditorKeyClass::Normal, [_, k]) if *k == key('z') => EditorLookup::Action("file-end".into()),
            (EditorKeyClass::Insert, [k]) if *k == key('(') => EditorLookup::App("electric-pair".into()),
            _ => EditorLookup::None,
        }
    }
}

#[test]
fn another_source_replaces_the_defaults() {
    let mut km = TableKeymap::with_source(Arc::new(Custom));
    assert_eq!(km.handle_key(&key('Q'), EditorMode::Normal), Command::DeleteLine);
    assert_eq!(
        km.handle_key(&key('d'), EditorMode::Normal),
        Command::Noop,
        "d is not bound here"
    );
    assert_eq!(km.handle_key(&key('3'), EditorMode::Normal), Command::Noop);
    assert_eq!(km.handle_key(&key('z'), EditorMode::Normal), Command::Noop);
    assert!(km.has_pending_key());
    assert_eq!(
        km.handle_key(&key('z'), EditorMode::Normal),
        Command::GotoLine(3),
        "3zz: line 3"
    );
}

#[test]
fn an_application_key_comes_back_as_its_token_and_other_keys_are_typed() {
    let mut km = TableKeymap::with_source(Arc::new(Custom));
    assert_eq!(
        km.handle_key(&key('('), EditorMode::Insert),
        Command::AppKey("electric-pair".into())
    );
    assert_eq!(km.handle_key(&key('x'), EditorMode::Insert), Command::InsertChar('x'));
}
