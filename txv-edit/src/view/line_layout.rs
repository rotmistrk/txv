//! LineLayout — a buffer line that the application draws itself.
//!
//! A delegate returns one for lines it wants to show differently, for
//! example a Markdown table row drawn with frames and wrapped cells. The
//! layout is a block of screen rows; the view puts the line number beside
//! the first row and treats the line as that many rows tall when it
//! scrolls and places the cursor.

use txv_core::prelude::Style;

use super::layout_cell::LayoutCell;

/// The screen rows of one buffer line.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LineLayout {
    rows: Vec<Vec<LayoutCell>>,
    cursor: Option<(usize, usize)>,
    hidden: bool,
    cursor_hidden: bool,
    gutter_mark: Option<(char, Style)>,
}

impl LineLayout {
    /// `rows` top to bottom; an empty list counts as one blank row.
    pub fn new(rows: Vec<Vec<LayoutCell>>) -> Self {
        Self {
            rows,
            ..Self::default()
        }
    }

    /// A line that takes no rows: another line's layout stands for it (the
    /// later lines of a block drawn as one picture).
    pub fn hidden() -> Self {
        Self {
            hidden: true,
            ..Self::default()
        }
    }

    /// Scroll anchor without a visible cursor: the view keeps `row` on
    /// screen (a layout taller than the view scrolls to it) and shows no
    /// cursor on this line.
    pub fn with_hidden_cursor(self, row: usize) -> Self {
        Self {
            cursor: Some((row, 0)),
            cursor_hidden: true,
            ..self
        }
    }

    /// Put `ch` in the gutter beside every row of this line.
    pub fn with_gutter_mark(self, ch: char, style: Style) -> Self {
        Self {
            gutter_mark: Some((ch, style)),
            ..self
        }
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

    /// Screen rows this line takes: at least 1, none for a hidden line.
    pub fn height(&self) -> usize {
        if self.hidden {
            0
        } else {
            self.rows.len().max(1)
        }
    }

    pub fn is_hidden(&self) -> bool {
        self.hidden
    }

    /// True when the cursor is not shown on this line (see [`Self::with_hidden_cursor`]).
    pub fn cursor_is_hidden(&self) -> bool {
        self.cursor_hidden
    }

    pub fn gutter_mark(&self) -> Option<(char, Style)> {
        self.gutter_mark
    }

    pub fn cursor(&self) -> Option<(usize, usize)> {
        self.cursor
    }
}
