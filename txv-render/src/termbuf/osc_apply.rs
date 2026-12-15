//! Apply parsed OSC events to the terminal buffer state.

use super::osc::{parse_osc, OscEvent};
use super::signal::TermSignal;
use super::vte_handler::Performer;

/// Signals kept while nobody drains them; the oldest are dropped first.
const MAX_QUEUED_SIGNALS: usize = 256;

impl Performer<'_> {
    /// Handle one OSC sequence: title, background query or a signal.
    pub(super) fn apply_osc(&mut self, params: &[&[u8]]) {
        match parse_osc(params) {
            Some(OscEvent::Title(t)) => *self.osc_title = Some(t),
            Some(OscEvent::Signal(s)) => self.emit_signal(s),
            Some(OscEvent::BackgroundQuery) => self.answer_background_query(),
            Some(OscEvent::Agent { phase, message }) => {
                if let Some(text) = message {
                    self.emit_signal(TermSignal::AgentActivity(text));
                }
                self.emit_signal(TermSignal::AgentState(phase));
            }
            None => {}
        }
    }

    /// Queue a signal for the host, bounded.
    pub(super) fn emit_signal(&mut self, signal: TermSignal) {
        if self.signals.len() >= MAX_QUEUED_SIGNALS {
            self.signals.remove(0);
        }
        self.signals.push(signal);
    }

    fn answer_background_query(&mut self) {
        let Some((r, g, b)) = self.bg_report else {
            return;
        };
        let reply = format!("\x1b]11;rgb:{r:02x}{r:02x}/{g:02x}{g:02x}/{b:02x}{b:02x}\x1b\\");
        self.responses.push(reply.into_bytes());
    }
}
