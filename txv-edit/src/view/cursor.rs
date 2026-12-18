//! cursor() implementation for EditorView.

use txv_core::prelude::*;

use super::EditorView;
use crate::editor::keymap::EditorMode;
use crate::settings::CursorStyle;
use crate::view::delegate::{CursorRender, EditorViewDelegate};
use crate::view::draw::sticky::sticky_line_count;

impl<D: EditorViewDelegate> EditorView<D> {
    pub(super) fn cursor_impl(&self) -> Option<CursorRequest> {
        let mode = self.editor.mode();
        if self.cmdline_active {
            return self.cmdline_cursor();
        }
        match self.delegate.cursor_render(mode) {
            CursorRender::Software(_) | CursorRender::None => return None,
            CursorRender::Hardware => {}
        }
        let gw = self.gutter_width();
        let line = self.editor.cursor_line();
        let col = self.editor.cursor_col();
        let scroll = self.editor.viewport_scroll();
        if line < scroll {
            return None;
        }
        let sticky_h = sticky_line_count(&self.editor);
        let avail = self.group.bounds().w().saturating_sub(gw) as usize;
        if self.cursor_line_hides_cursor(line, avail) {
            return None;
        }
        let laid_out = self.delegate_cursor(line, avail);
        let y = self.compute_cursor_y(line, scroll, avail, sticky_h, laid_out)?;
        let x = match laid_out {
            Some((_, cx)) => gw + cx as u16,
            None if self.editor.options().wrap() => {
                if avail == 0 {
                    gw
                } else {
                    gw + (col % avail) as u16
                }
            }
            None => gw + (col.saturating_sub(self.editor.h_scroll())) as u16,
        };
        let shape = self.cursor_shape(mode)?;
        Some(CursorRequest::new(x, y, shape))
    }

    /// True when the delegate draws the cursor line without a cursor.
    fn cursor_line_hides_cursor(&self, line: usize, avail: usize) -> bool {
        self.delegate.has_line_layouts()
            && self
                .delegate
                .line_layout(&self.editor, line, avail)
                .is_some_and(|l| l.cursor_is_hidden())
    }

    /// (row, x) of the cursor inside a delegate-drawn cursor line.
    fn delegate_cursor(&self, line: usize, avail: usize) -> Option<(usize, usize)> {
        if !self.delegate.has_line_layouts() {
            return None;
        }
        let layout = self.delegate.line_layout(&self.editor, line, avail)?;
        layout.cursor()
    }

    fn compute_cursor_y(
        &self,
        line: usize,
        scroll: usize,
        avail: usize,
        sticky_h: u16,
        laid_out: Option<(usize, usize)>,
    ) -> Option<u16> {
        let rows_aware = self.editor.options().wrap() || self.delegate.has_line_layouts();
        if !rows_aware {
            return Some((line - scroll) as u16 + sticky_h);
        }
        if avail == 0 {
            return None;
        }
        let above: usize = (scroll..line).map(|i| self.wrapped_line_height(i, avail)).sum();
        let within = match laid_out {
            Some((row, _)) => row,
            None if self.editor.options().wrap() => self.editor.cursor_col() / avail,
            None => 0,
        };
        let hidden = self.hidden_rows();
        Some((above + within).saturating_sub(hidden) as u16 + sticky_h)
    }

    fn cursor_shape(&self, mode: EditorMode) -> Option<CursorShape> {
        let opts = self.editor.options();
        let cs = match mode {
            EditorMode::Insert | EditorMode::Replace => opts.cursor_insert(),
            _ => opts.cursor_normal(),
        };
        match cs {
            CursorStyle::Bar => Some(CursorShape::Bar),
            CursorStyle::Block => Some(CursorShape::Block),
            CursorStyle::Underline => Some(CursorShape::Underline),
            CursorStyle::Software => None,
        }
    }

    fn cmdline_cursor(&self) -> Option<CursorRequest> {
        if let Some(child) = self.group.focused_child() {
            if let Some(req) = child.cursor() {
                let (ox, oy) = self.group.child_origin(self.group.focused_index());
                let x = req.x().saturating_add(ox);
                let y = req.y().saturating_add(oy);
                return Some(CursorRequest::new(x, y, req.shape()));
            }
        }
        let h = self.group.bounds().h();
        Some(CursorRequest::new(1, h.saturating_sub(1), CursorShape::Bar))
    }
}
