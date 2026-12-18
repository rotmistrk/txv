// Marker for mcp-lint: #[cfg(test)]
//! A block of lines drawn as one picture: the first line carries the
//! picture, the others are hidden and take no rows.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

use txv_core::prelude::*;

use super::delegate::EditorViewDelegate;
use super::{EditorView, LayoutCell, LineLayout};
use crate::editor::Editor;
use crate::settings::CursorStyle;

const WIDTH: u16 = 40;
const HEIGHT: u16 = 12;
/// The block is lines 3..=6; its picture has `PICTURE_ROWS` rows.
const FIRST: usize = 3;
const LAST: usize = 6;

struct BlockDelegate {
    picture_rows: usize,
    anchor: Arc<AtomicUsize>,
}

impl EditorViewDelegate for BlockDelegate {
    fn has_line_layouts(&self) -> bool {
        true
    }

    fn line_layout(&self, _editor: &Editor, line: usize, _avail: usize) -> Option<LineLayout> {
        if line == FIRST {
            let rows = (0..self.picture_rows)
                .map(|i| {
                    format!("pic-{i}")
                        .chars()
                        .map(|c| LayoutCell::new(c, Style::default()))
                        .collect()
                })
                .collect();
            let layout = LineLayout::new(rows).with_gutter_mark('▌', Style::default());
            return Some(layout.with_hidden_cursor(self.anchor.load(Ordering::Relaxed)));
        }
        (FIRST < line && line <= LAST).then(LineLayout::hidden)
    }

    /// Never rest inside the hidden lines: past the block going down, on its first line going up.
    fn settle_cursor(&mut self, editor: &mut Editor, from_line: usize) -> bool {
        let line = editor.cursor_line();
        if line <= FIRST || line > LAST {
            return false;
        }
        editor.set_cursor_line(if from_line < line {
            LAST + 1
        } else {
            FIRST
        });
        true
    }
}

fn view(picture_rows: usize, lines: usize) -> (EditorView<BlockDelegate>, Arc<AtomicUsize>) {
    let anchor = Arc::new(AtomicUsize::new(0));
    let delegate = BlockDelegate {
        picture_rows,
        anchor: Arc::clone(&anchor),
    };
    let mut v = EditorView::with_delegate(delegate);
    let text: Vec<String> = (0..lines).map(|i| format!("line {i}")).collect();
    v.editor_mut().replace_content(&text.join("\n"));
    v.editor_mut().options_mut().set_number(true);
    v.editor_mut().options_mut().set_wrap(false);
    v.editor_mut().options_mut().set_cursor_normal(CursorStyle::Bar);
    v.set_bounds(Rect::new(0, 0, WIDTH, HEIGHT));
    (v, anchor)
}

fn rows_of(v: &mut EditorView<BlockDelegate>) -> Vec<String> {
    v.draw();
    let buf = v.buffer_mut();
    (0..buf.height())
        .map(|y| {
            (0..buf.width())
                .map(|x| buf.cell(x, y))
                .filter(|c| c.width() > 0)
                .map(|c| c.ch())
                .collect::<String>()
        })
        .collect()
}

#[test]
fn hidden_lines_take_no_rows_and_the_lines_after_follow_the_picture() {
    let (mut v, _) = view(3, 20);
    let rows = rows_of(&mut v);
    assert!(rows[2].contains("line 2"), "{rows:?}");
    for (i, r) in rows[3..6].iter().enumerate() {
        assert!(r.contains(&format!("pic-{i}")), "{rows:?}");
    }
    assert!(rows[6].contains("line 7"), "lines 4-6 are hidden: {rows:?}");
    assert!(
        !rows.iter().any(|r| r.contains("line 4") || r.contains("line 5")),
        "{rows:?}"
    );
}

#[test]
fn the_screen_is_filled_past_hidden_lines() {
    let (mut v, _) = view(3, 20);
    let rows = rows_of(&mut v);
    assert!(
        rows[HEIGHT as usize - 1].contains("line "),
        "the last row shows a line: {rows:?}"
    );
    assert!(!rows.iter().any(|r| r.starts_with('~')), "{rows:?}");
}

#[test]
fn every_picture_row_has_the_gutter_mark() {
    let (mut v, _) = view(3, 20);
    let rows = rows_of(&mut v);
    let gw = v.gutter_width() as usize;
    for y in 3..6 {
        assert_eq!(rows[y].chars().nth(gw - 1), Some('▌'), "row {y}: {}", rows[y]);
    }
    assert_ne!(rows[2].chars().nth(gw - 1), Some('▌'));
    assert_ne!(rows[6].chars().nth(gw - 1), Some('▌'));
}

#[test]
fn no_cursor_is_shown_on_the_block_and_one_is_elsewhere() {
    let (mut v, _) = view(3, 20);
    v.editor_mut().set_cursor_line(FIRST);
    v.ensure_cursor_visible();
    assert!(v.cursor().is_none(), "hidden on the block");
    v.editor_mut().set_cursor_line(8);
    v.ensure_cursor_visible();
    assert!(v.cursor().is_some(), "shown on a plain line");
}

#[test]
fn a_picture_taller_than_the_view_scrolls_to_its_anchor_row() {
    let (mut v, anchor) = view(30, 20);
    v.editor_mut().set_cursor_line(FIRST);
    anchor.store(0, Ordering::Relaxed);
    v.ensure_cursor_visible();
    assert!(rows_of(&mut v)[0].contains("pic-0"));
    anchor.store(25, Ordering::Relaxed);
    v.ensure_cursor_visible();
    let rows = rows_of(&mut v);
    assert!(rows.iter().any(|r| r.contains("pic-25")), "{rows:?}");
    assert!(
        !rows.iter().any(|r| r.contains("pic-0 ") || r.ends_with("pic-0")),
        "{rows:?}"
    );
}

fn press(v: &mut EditorView<BlockDelegate>, ch: char) {
    v.handle(&Event::Key(KeyEvent::new(KeyCode::Char(ch), KeyMod::default())));
}

#[test]
fn the_cursor_steps_over_the_hidden_lines() {
    let (mut v, _) = view(3, 20);
    v.editor_mut().set_cursor_line(FIRST - 1);
    press(&mut v, 'j');
    assert_eq!(v.editor().cursor_line(), FIRST, "onto the block");
    press(&mut v, 'j');
    assert_eq!(v.editor().cursor_line(), LAST + 1, "past the block");
    press(&mut v, 'k');
    assert_eq!(v.editor().cursor_line(), FIRST, "back onto the block, not into it");
    press(&mut v, 'k');
    assert_eq!(v.editor().cursor_line(), FIRST - 1);
}
