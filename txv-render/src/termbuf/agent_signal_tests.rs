// Marker for mcp-lint: #[cfg(test)]
//! Agent states (`OSC 7501`): idle, working, done, blocked, and what the agent is doing.

use super::signal::{AgentPhase, BlockedOn, TermSignal};
use super::TermBuf;

fn signals(bytes: &[u8]) -> Vec<TermSignal> {
    let mut t = TermBuf::new(40, 5);
    t.process(bytes);
    let mut out = Vec::new();
    t.drain_signals(&mut |s| out.push(s));
    out
}

fn one(bytes: &[u8]) -> Option<TermSignal> {
    let mut all = signals(bytes);
    if all.len() == 1 {
        all.pop()
    } else {
        None
    }
}

#[test]
fn kiro_states_are_agent_phases() {
    assert_eq!(
        one(b"\x1b]7501;state=idle:app=kiro-cli\x1b\\"),
        Some(TermSignal::AgentState(AgentPhase::Idle))
    );
    assert_eq!(
        one(b"\x1b]7501;state=working:app=kiro-cli\x07"),
        Some(TermSignal::AgentState(AgentPhase::Working))
    );
    assert_eq!(
        one(b"\x1b]7501;state=done\x07"),
        Some(TermSignal::AgentState(AgentPhase::Done))
    );
}

#[test]
fn unknown_agent_state_is_ignored() {
    assert!(signals(b"\x1b]7501;state=dancing:app=x\x07").is_empty());
    assert!(signals(b"\x1b]7501;nonsense\x07").is_empty());
}

#[test]
fn kiro_waiting_for_approval_is_blocked_on_permission() {
    assert_eq!(
        one(b"\x1b]7501;state=blocked:kind=permission:app=kiro-cli\x07"),
        Some(TermSignal::AgentState(AgentPhase::Blocked(BlockedOn::Permission)))
    );
    assert_eq!(
        one(b"\x1b]7501;state=blocked:app=kiro-cli\x07"),
        Some(TermSignal::AgentState(AgentPhase::Blocked(BlockedOn::Other)))
    );
}

#[test]
fn a_state_message_is_decoded_and_comes_before_the_state() {
    // "Running Create the made-by-kiro file", as kiro sends it.
    let got = signals(b"\x1b]7501;state=working:msg=UnVubmluZyBDcmVhdGUgdGhlIG1hZGUtYnkta2lybyBmaWxl:app=kiro-cli\x07");
    assert_eq!(
        got,
        vec![
            TermSignal::AgentActivity("Running Create the made-by-kiro file".to_string()),
            TermSignal::AgentState(AgentPhase::Working),
        ]
    );
}

#[test]
fn a_bad_message_is_dropped_but_the_state_is_kept() {
    assert_eq!(
        signals(b"\x1b]7501;state=working:msg=!!!:app=kiro-cli\x07"),
        vec![TermSignal::AgentState(AgentPhase::Working)]
    );
}

#[test]
fn focus_reporting_follows_mode_1004() {
    let mut t = TermBuf::new(40, 5);
    assert!(!t.focus_reporting());
    t.process(b"\x1b[?1004h");
    assert!(t.focus_reporting());
    t.process(b"\x1b[?1004l");
    assert!(!t.focus_reporting());
    t.process(b"\x1b[?2004;1004h");
    assert!(t.focus_reporting(), "set together with another mode");
}
