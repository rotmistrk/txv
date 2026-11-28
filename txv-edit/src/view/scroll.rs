//! Scrolling: keep the cursor on screen, and how many rows each line takes.
//!
//! A line is one row, or several when it wraps or when the delegate draws
//! it itself (`LineLayout`). Scrolling is by line; a line taller than the
//! view is scrolled within (`row_offset`).

use txv_core::text::display_width;

use super::EditorView;
use crate::view::delegate::EditorViewDelegate;

impl<D: EditorViewDelegate> EditorView<D> {
    pub fn ensure_cursor_visible(&mut self) {
        let line = self.editor.cursor_line();
        let scroll = self.editor.viewport_scroll();
        let height = self.editor.viewport_height();
        let scrolloff = self.editor.options().scrolloff();
        if height == 0 {
            return;
        }
        let wrap = self.editor.options().wrap();
        // Lines taller than one row (wrapped, or laid out by the delegate)
        // need row-based scrolling.
        if wrap || self.delegate.has_line_layouts() {
            self.ensure_cursor_visible_wrapped(line, scroll, height, scrolloff);
        } else {
            self.ensure_cursor_visible_nowrap(line, scroll, height, scrolloff);
        }
        if !wrap && !self.cursor_line_has_layout() {
            self.ensure_cursor_visible_horizontal();
        }
    }

    fn cursor_line_has_layout(&self) -> bool {
        self.delegate.has_line_layouts()
            && self
                .delegate
                .line_layout(&self.editor, self.editor.cursor_line(), self.text_avail())
                .is_some()
    }

    fn ensure_cursor_visible_nowrap(&mut self, line: usize, scroll: usize, height: usize, scrolloff: usize) {
        if line < scroll + scrolloff {
            self.editor.set_viewport_scroll(line.saturating_sub(scrolloff));
        } else if line >= scroll + height - scrolloff {
            self.editor
                .set_viewport_scroll(line.saturating_sub(height - 1 - scrolloff));
        }
    }

    fn ensure_cursor_visible_horizontal(&mut self) {
        let col = self.editor.cursor_col();
        let avail = self.text_avail();
        let h_off = self.editor.h_scroll();
        if col < h_off {
            self.editor.set_h_scroll(col);
        } else if avail > 0 && col >= h_off + avail {
            self.editor.set_h_scroll(col - avail + 1);
        }
    }

    fn ensure_cursor_visible_wrapped(&mut self, line: usize, scroll: usize, height: usize, scrolloff: usize) {
        let avail = self.text_avail();
        if avail == 0 {
            return;
        }
        if self.scroll_within_tall_line(line, avail, height) {
            return;
        }
        self.row_offset = (usize::MAX, 0);
        // Compute visual row of cursor relative to scroll position
        let cursor_vrow = self.visual_rows_between(scroll, line, avail);
        let cursor_line_h = self.wrapped_line_height(line, avail);
        // Scroll up: cursor is above visible area
        if line < scroll + scrolloff {
            self.editor.set_viewport_scroll(line.saturating_sub(scrolloff));
            return;
        }
        // Scroll down: cursor's last visual row is below viewport
        if cursor_vrow + cursor_line_h > height.saturating_sub(scrolloff) {
            // Find new scroll so cursor fits within viewport with scrolloff margin
            let target_vrow = height.saturating_sub(scrolloff).saturating_sub(cursor_line_h);
            let new_scroll = self.find_scroll_for_visual_row(line, target_vrow, avail);
            self.editor.set_viewport_scroll(new_scroll);
        }
    }

    /// A delegate-drawn cursor line taller than the view: show the part of
    /// it holding the cursor, hiding rows above. False for any other line.
    fn scroll_within_tall_line(&mut self, line: usize, avail: usize, height: usize) -> bool {
        if !self.delegate.has_line_layouts() {
            return false;
        }
        let Some(layout) = self.delegate.line_layout(&self.editor, line, avail) else {
            return false;
        };
        if layout.height() <= height {
            return false;
        }
        let cursor_row = layout.cursor().map_or(0, |(row, _)| row);
        let hidden = if self.row_offset.0 == line {
            self.row_offset.1
        } else {
            0
        };
        let hidden = if cursor_row < hidden {
            cursor_row
        } else if cursor_row >= hidden + height {
            cursor_row + 1 - height
        } else {
            hidden
        };
        self.editor.set_viewport_scroll(line);
        self.row_offset = (line, hidden);
        true
    }

    /// Available text columns (viewport width minus gutter).
    fn text_avail(&self) -> usize {
        let gw = self.gutter_width() as usize;
        (self.group.bounds().w() as usize).saturating_sub(gw)
    }

    /// How many screen rows a buffer line takes: its delegate layout, or
    /// with wrapping the rows its text needs, else one.
    pub(super) fn wrapped_line_height(&self, line_idx: usize, avail: usize) -> usize {
        if self.delegate.has_line_layouts() {
            if let Some(layout) = self.delegate.line_layout(&self.editor, line_idx, avail) {
                return layout.height();
            }
        }
        if !self.editor.options().wrap() {
            return 1;
        }
        let line = self.editor.buf().line(line_idx).unwrap_or_default();
        let tw = self.editor.options().tab_width();
        let w = display_width(&line, tw) as usize;
        if w == 0 {
            1
        } else {
            w.div_ceil(avail)
        }
    }

    /// Sum of visual rows for buffer lines [from..to) with wrapping.
    fn visual_rows_between(&self, from: usize, to: usize, avail: usize) -> usize {
        let mut rows = 0;
        for i in from..to {
            rows += self.wrapped_line_height(i, avail);
        }
        rows
    }

    /// Find the scroll (buffer line) such that `target_line` appears at approximately
    /// `target_vrow` visual rows from the top.
    fn find_scroll_for_visual_row(&self, target_line: usize, target_vrow: usize, avail: usize) -> usize {
        // Walk backwards from target_line, accumulating visual rows
        let mut vrows = 0;
        let mut s = target_line;
        while s > 0 {
            s -= 1;
            let h = self.wrapped_line_height(s, avail);
            if vrows + h > target_vrow {
                return s + 1;
            }
            vrows += h;
        }
        0
    }
}
