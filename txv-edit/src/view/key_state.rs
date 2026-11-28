//! KeyState — what a key press can change in the editor, to tell whether
//! a delegate's key handler changed anything.

use crate::editor::keymap::EditorMode;
use crate::editor::Editor;

/// Buffer revision, cursor and mode at one moment.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct KeyState {
    pub(super) revision: u64,
    pub(super) line: usize,
    pub(super) col: usize,
    pub(super) mode: EditorMode,
}

impl KeyState {
    pub(super) fn of(editor: &Editor) -> Self {
        Self {
            revision: editor.buf().revision(),
            line: editor.cursor_line(),
            col: editor.cursor_col(),
            mode: editor.mode(),
        }
    }
}
