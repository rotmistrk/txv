//! Drawing a line the application laid out itself (`LineLayout`).

use txv_core::prelude::*;

use super::DrawParams;
use crate::view::layout_cell::LayoutCell;
use crate::view::line_layout::LineLayout;

/// Draw `layout` from screen row `start_row`, leaving out its first `skip`
/// rows (a line taller than the view, scrolled within). The caller has drawn
/// the gutter of the first row; the other rows get an empty gutter. Returns
/// the row after the last one drawn.
pub(super) fn draw_line_layout(
    buf: &mut Buffer,
    layout: &LineLayout,
    start_row: usize,
    skip: usize,
    p: &DrawParams,
) -> usize {
    let gutter_style = palette().style(StyleId::EditorGutter);
    for (i, cells) in layout.rows().iter().skip(skip).enumerate() {
        let y = start_row + i;
        if y >= p.h as usize {
            break;
        }
        if i > 0 {
            for x in 0..p.gutter_w {
                buf.put(x, y as u16, ' ', gutter_style);
            }
        }
        draw_cells(buf, cells, y as u16, p);
        if let (Some((ch, style)), true) = (layout.gutter_mark(), p.gutter_w > 0) {
            buf.put(p.gutter_w - 1, y as u16, ch, style);
        }
    }
    start_row + layout.height().saturating_sub(skip).max(1)
}

/// Put one row of cells at the text area's left edge, clipped to `avail`.
fn draw_cells(buf: &mut Buffer, cells: &[LayoutCell], y: u16, p: &DrawParams) {
    let mut col = 0usize;
    for cell in cells {
        let w = display_char_width(cell.ch()) as usize;
        if col + w > p.avail {
            break;
        }
        buf.put(p.gutter_w + col as u16, y, cell.ch(), cell.style());
        col += w;
    }
}
