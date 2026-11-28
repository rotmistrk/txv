//! LineLayout — a buffer line that the application draws itself.
//!
//! A delegate returns one for lines it wants to show differently, for
//! example a Markdown table row drawn with frames and wrapped cells. The
//! layout is a block of screen rows; the view puts the line number beside
//! the first row and treats the line as that many rows tall when it
//! scrolls and places the cursor.

use super::layout_cell::LayoutCell;

/// The screen rows of one buffer line.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LineLayout {
    rows: Vec<Vec<LayoutCell>>,
    cursor: Option<(usize, usize)>,
}

impl LineLayout {
    /// `rows` top to bottom; an empty list counts as one blank row.
    pub fn new(rows: Vec<Vec<LayoutCell>>) -> Self {
        Self { rows, cursor: None }
    }

    /// Where the text cursor is: (row within the layout, column from the
    /// left edge of the text area). Set only for the cursor's line.
    pub fn with_cursor(self, row: usize, x: usize) -> Self {
        Self {
            cursor: Some((row, x)),
            ..self
        }
    }

    pub fn rows(&self) -> &[Vec<LayoutCell>] {
        &self.rows
    }

    /// Screen rows this line takes (at least 1).
    pub fn height(&self) -> usize {
        self.rows.len().max(1)
    }

    pub fn cursor(&self) -> Option<(usize, usize)> {
        self.cursor
    }
}
