// Marker for mcp-lint: #[cfg(test)]
//! A delegate that handles keys itself (`on_key_pre`) and edits the text or
//! moves the cursor: the view reports what changed and keeps the cursor on
//! screen, as it does for keys the editor handles.

use std::sync::{Arc, Mutex};

use txv_core::prelude::*;

use super::delegate::EditorViewDelegate;
use super::EditorView;
use crate::editor::command::Command;
use crate::editor::keymap::EditorMode;
use crate::editor::{Editor, EditorAction};
use crate::settings::CursorStyle;

type Log = Arc<Mutex<Vec<String>>>;

/// `Z` rewrites line 250 and jumps there; `Y` edits line 3 and lets the
/// key go on to the editor (where it is `y`, a yank prefix); `M` enters
/// insert mode; anything else is left to the editor.
struct Handler {
    log: Log,
}

impl Handler {
    fn note(&self, what: &str) {
        if let Ok(mut log) = self.log.lock() {
            log.push(what.to_string());
        }
    }
}

impl EditorViewDelegate for Handler {
    fn on_key_pre(&mut self, key: &KeyEvent, editor: &mut Editor) -> Option<HandleResult> {
        match key.code() {
            KeyCode::Char('Z') => {
                let at = editor.buf().line_col_to_offset(250, 0).unwrap_or(0);
                editor.buf().insert(at, "REWRITTEN ");
                editor.set_cursor_line(250);
                editor.set_cursor_col(3);
                Some(HandleResult::Consumed)
            }
            KeyCode::Char('M') => {
                editor.execute(Command::EnterInsertMode);
                Some(HandleResult::Consumed)
            }
            KeyCode::Char('Y') => {
                let at = editor.buf().line_col_to_offset(3, 0).unwrap_or(0);
                editor.buf().insert(at, "EDITED ");
                None
            }
            _ => None,
        }
    }

    fn on_action_post(&mut self, action: &EditorAction, _editor: &Editor) {
        if *action == EditorAction::ContentChanged {
            self.note("content");
        }
    }

    fn on_cursor_moved(&mut self, _editor: &Editor) {
        self.note("cursor");
    }

    fn on_mode_changed(&mut self, _old: EditorMode, new: EditorMode, _editor: &Editor) {
        self.note(&format!("mode {new:?}"));
    }
}

fn changelog() -> String {
    (0..300)
        .map(|i| {
            format!(
                "v{i}.{}: paging works in every list and grep can be stopped from its tab",
                i % 7
            )
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn view() -> (EditorView<Handler>, Log) {
    let log: Log = Arc::new(Mutex::new(Vec::new()));
    let mut v = EditorView::with_delegate(Handler { log: log.clone() });
    v.editor_mut().replace_content(&changelog());
    v.editor_mut().options_mut().set_cursor_normal(CursorStyle::Bar);
    v.set_bounds(Rect::new(0, 0, 80, 20));
    (v, log)
}

fn press(v: &mut EditorView<Handler>, ch: char) {
    let key = KeyEvent::new(KeyCode::Char(ch), KeyMod::default());
    v.handle(&Event::Key(key));
}

fn events(log: &Log) -> Vec<String> {
    log.lock().map(|l| l.clone()).unwrap_or_default()
}

#[test]
fn a_handled_key_that_edits_and_jumps_is_reported_and_scrolled_to() {
    let (mut v, log) = view();
    press(&mut v, 'Z');
    assert_eq!(events(&log), ["content", "cursor"]);
    assert!(v
        .content()
        .lines()
        .nth(250)
        .is_some_and(|l| l.starts_with("REWRITTEN v250")));
    let req = v.cursor().unwrap_or_else(|| panic!("the cursor is on screen"));
    assert!(req.y() < 20, "cursor row {} within the 20-row view", req.y());
    v.draw();
    let buf = v.buffer_mut();
    let screen: String = (0..buf.height())
        .flat_map(|y| (0..buf.width()).map(move |x| (x, y)))
        .map(|(x, y)| buf.cell(x, y).ch())
        .collect();
    assert!(screen.contains("REWRITTEN v250"), "the edited line is drawn");
}

#[test]
fn a_key_that_edits_but_goes_on_to_the_editor_reports_the_edit_once() {
    let (mut v, log) = view();
    press(&mut v, 'Y');
    assert_eq!(
        events(&log),
        ["content"],
        "one content change, and the yank prefix moves nothing"
    );
    assert!(v.content().lines().nth(3).is_some_and(|l| l.starts_with("EDITED v3")));
}

#[test]
fn a_key_the_delegate_ignores_reports_nothing_extra() {
    let (mut v, log) = view();
    press(&mut v, 'N');
    press(&mut v, 'j');
    assert_eq!(events(&log), ["cursor"], "only the editor's own cursor move");
}

#[test]
fn a_delegate_that_changes_the_mode_is_reported() {
    let (mut v, log) = view();
    press(&mut v, 'M');
    assert_eq!(v.editor().mode(), EditorMode::Insert);
    assert_eq!(events(&log), ["mode Insert"]);
}
