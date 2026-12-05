//! Keeping the cursor inside the text, and what is under it.

use super::keymap::EditorMode;
use super::Editor;

impl Editor {
    /// Put the cursor at (`line`, `col`), kept inside the text for the
    /// current mode, and forget the column vertical moves were aiming for.
    pub fn place_cursor(&mut self, line: usize, col: usize) {
        self.cursor_line = line;
        self.cursor_col = col;
        self.desired_col = None;
        self.clamp_cursor();
    }

    pub fn clamp_col(&mut self) {
        let line_len = self.buf().line_len(self.cursor_line);
        let max = if self.mode == EditorMode::Insert || self.mode == EditorMode::Replace {
            line_len
        } else {
            line_len.saturating_sub(1)
        };
        let target = self.desired_col.unwrap_or(self.cursor_col);
        self.cursor_col = target.min(max);
    }

    pub fn clamp_cursor(&mut self) {
        let max_line = self.buf().line_count().saturating_sub(1);
        if self.cursor_line > max_line {
            self.cursor_line = max_line;
        }
        self.clamp_col();
    }

    /// Get the word under the cursor (alphanumeric + underscore).
    pub fn word_under_cursor(&self) -> Option<String> {
        let line = self.buf().line(self.cursor_line)?;
        let chars: Vec<char> = line.chars().collect();
        let col = self.cursor_col;
        if col >= chars.len() || !is_word_char(chars[col]) {
            return None;
        }
        let start = (0..col).rev().take_while(|&i| is_word_char(chars[i])).count();
        let begin = col - start;
        let end = (col..chars.len()).take_while(|&i| is_word_char(chars[i])).count() + col;
        Some(chars[begin..end].iter().collect())
    }
}

fn is_word_char(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}
