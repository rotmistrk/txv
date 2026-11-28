// Marker for mcp-lint: #[cfg(test)]
//! Lines drawn by the delegate (`LineLayout`): drawing, scrolling and the
//! cursor treat them as several rows tall.

use txv_core::prelude::*;

use super::delegate::EditorViewDelegate;
use super::{EditorView, LayoutCell, LineLayout};
use crate::editor::Editor;
use crate::settings::CursorStyle;

/// Columns of each chunk a long `|` line is split into.
const CHUNK: usize = 20;

/// Draws every line that starts with `|` as chunks of `CHUNK` characters,
/// one chunk per row, the way a table cell wraps.
struct ChunkDelegate;

impl EditorViewDelegate for ChunkDelegate {
    fn has_line_layouts(&self) -> bool {
        true
    }

    fn line_layout(&self, editor: &Editor, line: usize, _avail: usize) -> Option<LineLayout> {
        let text = editor.buf().line(line)?;
        if !text.starts_with('|') {
            return None;
        }
        let chars: Vec<char> = text.chars().collect();
        let rows = chars
            .chunks(CHUNK)
            .map(|c| c.iter().map(|ch| LayoutCell::new(*ch, Style::default())).collect())
            .collect();
        let layout = LineLayout::new(rows);
        if line == editor.cursor_line() {
            let col = editor.cursor_col();
            return Some(layout.with_cursor(col / CHUNK, col % CHUNK));
        }
        Some(layout)
    }
}

/// A runbook: every 6th line from line 3 is a long table row (a few rows tall).
fn runbook(lines: usize) -> String {
    (0..lines)
        .map(|i| {
            if i % 6 == 3 {
                format!("| step {i} | drain the canary pool, wait for the error budget, then shift 5% of traffic |")
            } else {
                format!("Line {i}: notes on the rollout of region {} and its owners", i % 9)
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

const WIDTH: u16 = 60;
const HEIGHT: u16 = 24;

fn view(lines: usize) -> EditorView<ChunkDelegate> {
    let mut v = EditorView::with_delegate(ChunkDelegate);
    v.editor_mut().replace_content(&runbook(lines));
    v.editor_mut().options_mut().set_number(true);
    v.editor_mut().options_mut().set_wrap(false);
    v.editor_mut().options_mut().set_cursor_normal(CursorStyle::Bar);
    v.set_bounds(Rect::new(0, 0, WIDTH, HEIGHT));
    v
}

/// The chunk-sized pieces of line `line` of the runbook.
fn chunks(line: usize) -> Vec<String> {
    let text = runbook(line + 1).lines().last().unwrap_or_default().to_string();
    text.chars()
        .collect::<Vec<_>>()
        .chunks(CHUNK)
        .map(|c| c.iter().collect())
        .collect()
}

fn rows_of(v: &mut EditorView<ChunkDelegate>) -> Vec<String> {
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
fn a_laid_out_line_takes_several_rows_and_pushes_the_rest_down() {
    let mut v = view(120);
    let rows = rows_of(&mut v);
    let parts = chunks(3);
    assert_eq!(parts.len(), 5, "a long row wraps to 5 chunks: {parts:?}");
    assert!(rows[2].contains("Line 2:"), "{rows:?}");
    for (i, part) in parts.iter().enumerate() {
        assert!(
            rows[3 + i].contains(part.as_str()),
            "chunk {i} {part:?} in row {}: {}",
            3 + i,
            rows[3 + i]
        );
    }
    assert!(
        rows[3 + parts.len()].contains("Line 4:"),
        "line 4 follows the chunks: {rows:?}"
    );
}

#[test]
fn the_line_number_is_beside_the_first_row_only() {
    let mut v = view(120);
    let rows = rows_of(&mut v);
    assert!(rows[3].trim_start().starts_with("4 "), "{}", rows[3]);
    assert!(
        rows[4].starts_with("  ") && !rows[4].trim_start().starts_with(|c: char| c.is_ascii_digit()),
        "{}",
        rows[4]
    );
    assert!(rows[8].trim_start().starts_with("5 "), "{}", rows[8]);
}

#[test]
fn the_cursor_sits_in_the_row_and_column_the_layout_names() {
    let mut v = view(120);
    v.editor_mut().set_cursor_line(3);
    v.editor_mut().set_cursor_col(45);
    v.ensure_cursor_visible();
    let gutter = v.gutter_width();
    let req = v.cursor().unwrap_or_else(|| panic!("no hardware cursor"));
    assert_eq!((req.y(), req.x()), (3 + 2, gutter + 5), "col 45 is chunk 2, offset 5");
}

#[test]
fn a_line_below_tall_rows_has_its_cursor_row_counted_with_their_heights() {
    let mut v = view(120);
    v.editor_mut().set_cursor_line(10);
    v.editor_mut().set_cursor_col(0);
    v.ensure_cursor_visible();
    // Table rows at lines 3 and 9 are 5 rows tall: lines 0-9 take 10 + 4 + 4 rows.
    let y = v.cursor().map(|r| r.y()).unwrap_or(u16::MAX);
    assert_eq!(y, 18);
}

#[test]
fn going_down_keeps_the_cursor_on_screen_even_with_tall_rows() {
    let mut v = view(120);
    for line in (0..120).step_by(7) {
        v.editor_mut().set_cursor_line(line);
        v.editor_mut().set_cursor_col(0);
        v.ensure_cursor_visible();
        let req = v.cursor().unwrap_or_else(|| panic!("line {line}: no cursor"));
        assert!(req.y() < HEIGHT, "line {line} drawn at row {} of {HEIGHT}", req.y());
        let shown = rows_of(&mut v);
        assert!(
            shown.iter().any(|r| r.contains(&format!("{} ", line + 1))),
            "line {line} number visible"
        );
    }
    // And back up again.
    for line in (0..120).rev().step_by(11) {
        v.editor_mut().set_cursor_line(line);
        v.ensure_cursor_visible();
        assert!(v.cursor().is_some_and(|r| r.y() < HEIGHT), "line {line} on the way up");
    }
}

#[test]
fn a_table_row_taller_than_the_view_still_shows_its_cursor_row() {
    let mut v = EditorView::with_delegate(ChunkDelegate);
    let long = format!("| {} |", "word ".repeat(120));
    v.editor_mut().replace_content(&format!("intro\n{long}\noutro"));
    v.editor_mut().options_mut().set_wrap(false);
    v.editor_mut().options_mut().set_cursor_normal(CursorStyle::Bar);
    v.set_bounds(Rect::new(0, 0, WIDTH, 8));
    v.editor_mut().set_cursor_line(1);
    v.editor_mut().set_cursor_col(250);
    v.ensure_cursor_visible();
    assert!(
        v.cursor().is_some_and(|r| r.y() < 8),
        "row of a 600-char line within 8 rows"
    );
    let chunk: String = long.chars().skip(240).take(CHUNK).collect();
    let rows = rows_of(&mut v);
    assert!(
        rows.iter().any(|r| r.contains(chunk.as_str())),
        "the chunk with the cursor is drawn: {rows:?}"
    );

    // Back to the start of the row: its first chunk is drawn again.
    v.editor_mut().set_cursor_col(0);
    v.ensure_cursor_visible();
    let first: String = long.chars().take(CHUNK).collect();
    let rows = rows_of(&mut v);
    assert!(
        rows.iter().any(|r| r.contains(first.as_str())),
        "top of the row shown again: {rows:?}"
    );
    assert_eq!(v.cursor().map(|r| r.y()), Some(0));
}

#[test]
fn lines_without_a_layout_still_draw_and_scroll_as_before() {
    let mut v = EditorView::with_delegate(ChunkDelegate);
    let plain: String = (0..80).map(|i| format!("plain line {i}\n")).collect();
    v.editor_mut().replace_content(&plain);
    v.editor_mut().options_mut().set_wrap(false);
    v.editor_mut().options_mut().set_cursor_normal(CursorStyle::Bar);
    v.set_bounds(Rect::new(0, 0, WIDTH, HEIGHT));
    v.editor_mut().set_cursor_line(60);
    v.ensure_cursor_visible();
    let rows = rows_of(&mut v);
    assert!(rows.iter().any(|r| r.contains("plain line 60")));
    assert!(v.cursor().is_some_and(|r| r.y() < HEIGHT));
}
