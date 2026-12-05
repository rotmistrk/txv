//! `EditorKeySource` — where the editor's key bindings come from.
//!
//! The editor asks on every key, so an application can rebind keys live.
//! `DefaultEditorKeys` is the built-in vi layout.

use std::fmt;

use txv_core::event::KeyEvent;

/// The binding tables of the editor, one per group of modes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EditorKeyClass {
    /// Normal mode.
    Normal,
    /// Insert and replace mode: unbound characters are typed.
    Insert,
    /// Visual, visual-line and visual-block mode.
    Visual,
}

impl EditorKeyClass {
    /// The class name applications use (`editor.normal`, ...).
    pub fn name(self) -> &'static str {
        match self {
            Self::Normal => "editor.normal",
            Self::Insert => "editor.insert",
            Self::Visual => "editor.visual",
        }
    }
}

/// What keys (pressed in turn) are bound to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EditorLookup {
    /// An editor action (`action_table::ACTIONS`).
    Action(String),
    /// Something the application runs; the editor returns it as
    /// `EditorAction::AppKey` with this token.
    App(String),
    /// The keys start a longer sequence.
    Prefix,
    /// Not bound.
    None,
}

/// Answers "what are these keys bound to in this class?".
pub trait EditorKeySource: Send + Sync + fmt::Debug {
    fn lookup(&self, class: EditorKeyClass, keys: &[KeyEvent]) -> EditorLookup;
}
