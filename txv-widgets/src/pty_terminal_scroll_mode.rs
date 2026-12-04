//! Scroll mode for PtyTerminal: a toggle that holds the history still and
//! lets arrows, PgUp/PgDn and Home/End move through it.
//!
//! With a live cursor area (`cursor_area_lines` > 0 and room for it) the
//! view is split, and keys that do not scroll go to the program while scroll
//! mode stays. Without it, such a key leaves scroll mode first.

use txv_core::prelude::*;

use crate::pty_page_keys::PageKeys;
use crate::pty_terminal::PtyTerminal;

impl PtyTerminal {
    /// Turn scroll mode on or off.
    pub fn toggle_scroll_mode(&mut self) {
        if self.scroll_mode.active {
            self.leave_scroll_mode();
        } else {
            self.enter_scroll_mode();
        }
    }

    pub fn in_scroll_mode(&self) -> bool {
        self.scroll_mode.active
    }

    /// True when the program wrote output since scroll mode started.
    pub fn scroll_has_new_output(&self) -> bool {
        self.scroll_mode.active && self.scroll_mode.new_output
    }

    /// (lines back from the newest, lines of history kept).
    pub fn scroll_position(&self) -> (usize, usize) {
        (self.scroll_offset, self.termbuf.scrollback_len())
    }

    /// What PgUp/PgDn do outside scroll mode.
    pub fn set_page_keys(&mut self, keys: PageKeys) {
        self.scroll_mode.page_keys = keys;
    }

    pub(crate) fn page_keys(&self) -> PageKeys {
        self.scroll_mode.page_keys
    }

    pub(crate) fn enter_scroll_mode(&mut self) {
        self.scroll_mode.active = true;
        self.scroll_mode.new_output = false;
        if self.can_pin() && !self.pinned_mode {
            self.enter_pinned();
        }
        self.state.mark_dirty();
    }

    pub(crate) fn leave_scroll_mode(&mut self) {
        self.scroll_mode.active = false;
        self.scroll_mode.new_output = false;
        self.exit_pinned();
        self.state.mark_dirty();
    }

    /// True while the split view (history above, live lines below) is shown.
    pub(crate) fn split_view(&self) -> bool {
        self.pinned_mode && self.can_pin()
    }

    /// A key in scroll mode. None when the key is not a scroll key and
    /// should go to the program (scroll mode has been left first when the
    /// view is not split).
    pub(crate) fn handle_scroll_key(&mut self, key: &KeyEvent) -> Option<HandleResult> {
        let page = self.scrollback_area_height().saturating_sub(1).max(1);
        match key.code() {
            KeyCode::Esc => {
                self.leave_scroll_mode();
                return Some(HandleResult::Consumed);
            }
            KeyCode::Up => self.scroll_back(1),
            KeyCode::Down => self.scroll_forward(1),
            KeyCode::PageUp => self.scroll_back(page),
            KeyCode::PageDown => self.scroll_forward(page),
            KeyCode::Home => self.scroll_back(usize::MAX),
            KeyCode::End => self.scroll_forward(usize::MAX),
            _ => {
                if !self.split_view() {
                    self.leave_scroll_mode();
                }
                return None;
            }
        }
        self.state.mark_dirty();
        Some(HandleResult::Consumed)
    }

    /// Move `lines` toward older history, as far as it goes.
    pub(crate) fn scroll_back(&mut self, lines: usize) {
        if self.pinned_mode {
            let floor = self.scrollback_area_height();
            let index = self.pinned_bottom_index().saturating_sub(lines).max(floor);
            self.set_pinned_bottom_index(index);
            self.scroll_offset = self.total_lines().saturating_sub(index);
        } else {
            let max = self.termbuf.scrollback_len();
            self.scroll_offset = self.scroll_offset.saturating_add(lines).min(max);
        }
    }

    /// Move `lines` toward the newest output, stopping at the live screen
    /// (scroll mode stays on).
    pub(crate) fn scroll_forward(&mut self, lines: usize) {
        if self.pinned_mode {
            let live = self.live_top_index();
            let index = self.pinned_bottom_index().saturating_add(lines).min(live);
            self.set_pinned_bottom_index(index);
            self.scroll_offset = self.total_lines().saturating_sub(index);
        } else {
            self.scroll_offset = self.scroll_offset.saturating_sub(lines);
        }
    }

    /// Output arrived: note it, and in the full-pane view keep the same
    /// lines on screen (`added` lines entered the history).
    pub(crate) fn scroll_mode_output(&mut self, added: usize) {
        if !self.scroll_mode.active {
            return;
        }
        self.scroll_mode.new_output = true;
        if !self.pinned_mode && self.scroll_offset > 0 {
            let max = self.termbuf.scrollback_len();
            self.scroll_offset = self.scroll_offset.saturating_add(added).min(max);
        }
    }

    /// Lines of scrollback and grid together.
    pub(crate) fn total_lines(&self) -> usize {
        self.termbuf.scrollback_len() + self.termbuf.grid_rows() as usize
    }

    /// PgUp/PgDn outside scroll mode go to the program in `App` mode, and
    /// always while the program shows the alternate screen (a pager or an
    /// editor pages itself).
    pub(crate) fn page_key_to_program(&self, key: &KeyEvent) -> bool {
        let to_program = self.page_keys() == PageKeys::App || self.termbuf.alt_screen_active();
        to_program && matches!(key.code(), KeyCode::PageUp | KeyCode::PageDown)
    }

    /// Whether programs may use the alternate screen (`terminal.alt-screen`).
    pub fn set_alt_screen_enabled(&mut self, enabled: bool) {
        self.termbuf.set_alt_screen_enabled(enabled);
    }

    /// True while the program shows the alternate screen.
    pub fn alt_screen_active(&self) -> bool {
        self.termbuf.alt_screen_active()
    }
}
