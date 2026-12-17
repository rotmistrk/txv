//! `PtyTerminal::apply_signal`: a host-supplied signal drives the tab badge.

use txv_core::prelude::*;
use txv_render::termbuf::{AgentPhase, TermBuf, TermSignal};

use crate::pty_scroll_mode::ScrollMode;
use crate::pty_signals::SignalBadge;
use crate::pty_terminal::PtyTerminal;

fn terminal() -> PtyTerminal {
    PtyTerminal {
        state: ViewState::default(),
        termbuf: TermBuf::with_scrollback(20, 5, 10),
        session: None,
        base_title: "t".to_string(),
        title: "t".to_string(),
        osc_suffix: String::new(),
        prev_cols: 20,
        prev_rows: 5,
        exited: true,
        scroll_offset: 0,
        had_output: false,
        pinned_mode: false,
        pinned_bottom_hist: 0,
        cursor_area_lines: 5,
        scroll_mode: ScrollMode::default(),
        signals: Default::default(),
    }
}

#[test]
fn an_applied_agent_state_sets_the_badge() {
    let mut term = terminal();
    assert_eq!(term.signal_badge(), None);
    term.apply_signal(TermSignal::AgentState(AgentPhase::Working));
    assert_eq!(term.signal_badge(), Some(SignalBadge::Working(None)));
    term.apply_signal(TermSignal::AgentState(AgentPhase::Idle));
    assert_eq!(term.signal_badge(), Some(SignalBadge::Idle));
}

#[test]
fn an_applied_activity_is_readable_until_the_turn_ends() {
    let mut term = terminal();
    term.apply_signal(TermSignal::AgentActivity("Edit src/main.rs".to_string()));
    assert_eq!(term.agent_activity(), Some("Edit src/main.rs"));
    term.apply_signal(TermSignal::AgentState(AgentPhase::Done));
    assert_eq!(term.agent_activity(), None);
}
