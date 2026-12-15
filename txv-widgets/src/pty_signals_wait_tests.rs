// Marker for mcp-lint: #[cfg(test)]
//! An agent waiting for the user (approval prompt): the badge, one notification
//! per wait, and what it waits on.

use crate::pty_signals::SignalBadge;
use crate::pty_signals_tests::{kiro, output, terminal};
use crate::pty_terminal::PtyTerminal;

const BLOCKED: &[u8] = b"\x1b]7501;state=blocked:kind=permission:app=kiro-cli\x07";
const ACTIVITY: &[u8] =
    b"\x1b]7501;state=working:msg=UnVubmluZyBDcmVhdGUgdGhlIG1hZGUtYnkta2lybyBmaWxl:app=kiro-cli\x07";

fn notes(t: &mut PtyTerminal) -> Vec<String> {
    let mut got = Vec::new();
    t.drain_notifications(&mut |_, body| got.push(body.to_string()));
    got
}

#[test]
fn waiting_for_approval_needs_input_and_says_what_waits() {
    let mut t = terminal();
    output(&mut t, ACTIVITY);
    output(&mut t, BLOCKED);
    assert_eq!(t.signal_badge(), Some(SignalBadge::NeedsInput));
    assert_eq!(
        notes(&mut t),
        ["waiting for approval: Running Create the made-by-kiro file"]
    );
    assert_eq!(t.unread_signals(), 1);
}

#[test]
fn an_answer_ends_the_wait() {
    let mut t = terminal();
    output(&mut t, BLOCKED);
    output(&mut t, &kiro("working"));
    assert_eq!(t.signal_badge(), Some(SignalBadge::Working(None)));
    output(&mut t, &kiro("done"));
    assert_eq!(t.signal_badge(), Some(SignalBadge::Unread));
}

#[test]
fn waiting_while_looking_at_the_tab_is_not_a_notification() {
    let mut t = terminal();
    t.state.set_focused(true);
    output(&mut t, BLOCKED);
    assert_eq!(t.signal_badge(), Some(SignalBadge::NeedsInput));
    assert!(notes(&mut t).is_empty());
    assert_eq!(t.unread_signals(), 0);
}

#[test]
fn waiting_without_a_known_action_still_says_so() {
    let mut t = terminal();
    output(&mut t, b"\x1b]7501;state=blocked:app=kiro-cli\x07");
    assert_eq!(notes(&mut t), ["waiting for you"]);
}

#[test]
fn the_activity_is_kept_until_the_turn_ends() {
    let mut t = terminal();
    output(&mut t, ACTIVITY);
    assert_eq!(t.agent_activity(), Some("Running Create the made-by-kiro file"));
    output(&mut t, &kiro("done"));
    assert_eq!(t.agent_activity(), None);
}
