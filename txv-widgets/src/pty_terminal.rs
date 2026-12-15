//! PtyTerminal — a View that owns a TermBuf + PtySession.

use txv_core::cursor::{CursorRequest, CursorShape};
use txv_core::event::Event;
use txv_core::prelude::*;
use txv_render::termbuf::TermBuf;

use crate::pty_scroll_mode::ScrollMode;
use crate::pty_session::PtySession;
use crate::pty_signals::TerminalSignals;

/// Terminal view backed by a real PTY process.
pub struct PtyTerminal {
    pub(crate) state: ViewState,
    pub(crate) termbuf: TermBuf,
    pub(crate) session: Option<PtySession>,
    pub(crate) base_title: String,
    pub(crate) title: String,
    pub(crate) osc_suffix: String,
    pub(crate) prev_cols: u16,
    pub(crate) prev_rows: u16,
    pub(crate) exited: bool,
    pub(crate) scroll_offset: usize,
    /// Set when PTY produces output; cleared by `clear_output_flag()`.
    pub(crate) had_output: bool,
    /// When true, scrollback view is pinned and new output goes to gap.
    pub(crate) pinned_mode: bool,
    /// Bottom of the frozen top area, in history coordinates
    /// (index + scrollback_evicted). Stays on the same content while output
    /// arrives, even after the scrollback ring is full. See pty_terminal_pin.rs.
    pub(crate) pinned_bottom_hist: usize,
    /// Number of lines to show at bottom for live cursor area (0 = simple freeze).
    pub(crate) cursor_area_lines: u16,
    /// Scroll mode (toggled by the app) and what PgUp/PgDn do outside it.
    pub(crate) scroll_mode: ScrollMode,
    /// What the program told us through OSC sequences and the bell.
    pub(crate) signals: TerminalSignals,
}

impl PtyTerminal {
    /// Returns true if the terminal received output since last `clear_output_flag()`.
    pub fn has_fresh_output(&self) -> bool {
        self.had_output
    }

    /// True once the program in the terminal has exited.
    pub fn is_exited(&self) -> bool {
        self.exited
    }

    /// Clear the fresh output flag (call after reading badge state).
    pub fn clear_output_flag(&mut self) {
        self.had_output = false;
    }

    /// Write raw bytes to the PTY (for programmatic input).
    pub fn write_input(&mut self, data: &[u8]) {
        if let Some(session) = self.session.as_mut() {
            session.write(data);
        }
    }

    fn poll_and_feed(&mut self) {
        if self.exited {
            return;
        }
        let Some(session) = self.session.as_mut() else {
            return;
        };
        if let Some(data) = session.poll() {
            log::trace!("PTY data: {} bytes", data.len());
            let history = self.termbuf.scrollback_len() + self.termbuf.scrollback_evicted();
            self.sync_background_report();
            self.termbuf.process(&data);
            self.fold_signals();
            let added = (self.termbuf.scrollback_len() + self.termbuf.scrollback_evicted()).saturating_sub(history);
            self.scroll_mode_output(added);

            if !self.pinned_mode && !self.scroll_mode.active {
                self.scroll_offset = 0;
            }
            // Pinned mode: the pin is in history coordinates (pty_terminal_pin.rs), so it stays put
            self.had_output = true;
            self.state.mark_dirty();
        } else if !session.is_alive() {
            self.exited = true;
            self.title = format!("{} [exited]", self.base_title);
            self.session = None;
            self.state.mark_dirty();
            return;
        }
        if let Some(session) = self.session.as_mut() {
            for resp in self.termbuf.drain_responses() {
                session.write(&resp);
            }
        }
        if let Some(osc_title) = self.termbuf.take_title() {
            self.osc_suffix = osc_title;
            self.state.mark_dirty();
        }
    }
}

impl View for PtyTerminal {
    delegate_view_state!(state, override { title, subtitle, set_bounds, needs_redraw, draw, cursor });

    fn title(&self) -> &str {
        &self.title
    }

    fn subtitle(&self) -> &str {
        &self.osc_suffix
    }

    fn cursor(&self) -> Option<CursorRequest> {
        if !self.state.is_focused() || self.exited || self.scroll_offset > 0 {
            return None;
        }
        let (cx, cy) = self.termbuf.cursor();
        let w = self.state.bounds().w();
        let h = self.state.bounds().h();
        // Clamp to valid range (child may report position at boundary)
        let cx = cx.min(w.saturating_sub(1));
        let cy = cy.min(h.saturating_sub(1));
        Some(CursorRequest::new(cx, cy, CursorShape::Block))
    }

    fn needs_redraw(&self) -> bool {
        self.state.is_dirty()
    }

    fn set_bounds(&mut self, r: Rect) {
        self.state.set_bounds(r);
        self.state.mark_dirty();
        let cols = r.w();
        let rows = r.h();
        if cols > 0 && rows > 0 && (cols != self.prev_cols || rows != self.prev_rows) {
            self.prev_cols = cols;
            self.prev_rows = rows;
            if self.session.is_some() {
                // Live PTY: simple resize, shell will redraw
                self.termbuf.resize_simple(cols, rows);
            } else {
                // Dead session: reflow for scrollback review
                self.termbuf.resize(cols, rows);
            }
            if let Some(session) = &self.session {
                session.resize(cols, rows);
            }
        }
    }

    fn draw(&mut self) {
        let w = self.state.buffer_mut().width();
        let h = self.state.buffer_mut().height();
        if w == 0 || h == 0 {
            return;
        }
        let cursor_area = self.cursor_area_lines;

        // Pinned mode with split view: scrollback + separator + cursor area
        // Falls back to simple scrollback if window too small
        if self.pinned_mode && cursor_area > 0 && h > cursor_area + 1 {
            self.draw_pinned_mode(w, h, cursor_area);
        } else if self.scroll_offset == 0 && !self.pinned_mode {
            self.draw_live_grid(w, h);
        } else {
            self.draw_scrollback_to_buf();
        }
    }

    fn handle(&mut self, event: &Event) -> HandleResult {
        match event {
            Event::Tick => {
                self.poll_and_feed();
                self.settle_signals();
                HandleResult::Ignored
            }
            Event::Paste(text) => self.handle_paste(text),
            Event::Key(key) => self.handle_key(key),
            _ => HandleResult::Ignored,
        }
    }

    fn can_close(&self) -> CloseResult {
        if self.exited {
            CloseResult::Ok
        } else {
            CloseResult::Denied("process still running".to_string())
        }
    }
}

impl PtyTerminal {
    fn draw_live_grid(&mut self, w: u16, h: u16) {
        let rh = self.termbuf.grid_rows().min(h);
        let rw = self.prev_cols.min(w);
        for y in 0..rh {
            if let Some(line) = self.termbuf.grid_line(y as usize) {
                for (x, tc) in line.iter().enumerate().take(rw as usize) {
                    self.state.buffer_mut().put(x as u16, y, tc.ch(), tc.style());
                }
            }
        }
        if !self.termbuf.cursor_visible() {
            return;
        }
        let (cx, cy) = self.termbuf.cursor();
        if cx < w && cy < h {
            let cell = self.state.buffer_mut().cell(cx, cy);
            let mut style = cell.style();
            style.swap_fg_bg();
            let ch = cell.ch();
            self.state.buffer_mut().put(cx, cy, ch, style);
        }
    }
}
