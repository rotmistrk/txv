//! The coloured parts of a tab: its status word and its badge, drawn over
//! the tab's text in their own foreground at the columns recorded for them.

use txv_core::prelude::*;

use super::face_columns::FaceColumns;
use super::TabBar;

impl TabBar {
    /// Recolour tab `tab_idx`'s status word and badge; its text starts at `x`.
    pub(crate) fn emit_colored_parts(&mut self, x: u16, tab_idx: usize, bg: Color, columns: FaceColumns) {
        let Some(face) = self.faces.get(tab_idx) else {
            return;
        };
        let status = face.status.clone();
        let (status_style, badge, badge_style) = (face.status_style, face.badge.clone(), face.badge_style);
        if let (Some((at, _)), Some(style)) = (columns.status, status_style) {
            self.paint(x + at as u16, &status, Style::new(style.fg(), bg));
        }
        if let (Some(at), Some(badge), Some(style)) = (columns.badge, badge, badge_style) {
            self.paint(x + at as u16, &badge, Style::new(style.fg(), bg));
        }
    }

    /// Print `text` at `x` (clipped by the buffer).
    fn paint(&mut self, x: u16, text: &str, style: Style) {
        self.state.buffer_mut().print(x, 0, text, style);
    }
}
