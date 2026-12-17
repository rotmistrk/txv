//! PtyTerminal: fold program signals (OSC, bell) into tab state.

use txv_core::palette::{palette, StyleId};
use txv_render::termbuf::TermSignal;

use crate::pty_signals::SignalBadge;
use crate::pty_terminal::PtyTerminal;

impl PtyTerminal {
    /// Move the signals the terminal buffer collected into the signal state.
    pub(crate) fn fold_signals(&mut self) {
        let focused = self.state.is_focused();
        let signals = &mut self.signals;
        self.termbuf.drain_signals(&mut |s| signals.apply(s, focused));
    }

    /// Focused terminals have seen everything; call once per tick.
    pub(crate) fn settle_signals(&mut self) {
        if self.state.is_focused() {
            self.signals.on_focus();
        }
    }

    /// Tell the program our background colour when it asks (`OSC 11;?`).
    pub(crate) fn sync_background_report(&mut self) {
        self.termbuf.set_background_color(palette().style(StyleId::Text).bg());
    }

    /// The badge the program's own signals call for, if it sent any.
    pub fn signal_badge(&self) -> Option<SignalBadge> {
        self.signals.badge()
    }

    /// Fold in a signal the host learned about from outside the byte stream,
    /// for instance from an agent's hook.
    pub fn apply_signal(&mut self, signal: TermSignal) {
        let focused = self.state.is_focused();
        self.signals.apply(signal, focused);
    }

    /// Notifications and bells since this terminal was last focused.
    pub fn unread_signals(&self) -> usize {
        self.signals.unread()
    }

    /// Tell the program that the outer terminal gained or lost focus, if it
    /// asked for that (`CSI ?1004h`; Kiro does).
    pub fn report_focus(&mut self, focused: bool) {
        if !self.termbuf.focus_reporting() {
            return;
        }
        let seq: &[u8] = if focused {
            b"\x1b[I"
        } else {
            b"\x1b[O"
        };
        self.write_input(seq);
    }

    /// What the agent in the terminal last said it is doing (until its turn ends).
    pub fn agent_activity(&self) -> Option<&str> {
        self.signals.activity()
    }

    /// Working directory the program reported through OSC 7 / 1337.
    pub fn reported_cwd(&self) -> Option<&str> {
        self.signals.cwd()
    }

    /// Hand notifications the program sent to `visitor` (title, body), once each.
    pub fn drain_notifications(&mut self, visitor: &mut dyn FnMut(Option<&str>, &str)) {
        self.signals.drain_notifications(visitor);
    }
}
