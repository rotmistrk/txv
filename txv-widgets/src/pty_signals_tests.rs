// Marker for mcp-lint: #[cfg(test)]
//! Terminal signals folded into a tab badge: from bytes to what the tab shows.

use txv_core::prelude::*;
use txv_render::termbuf::TermBuf;

use crate::pty_scroll_mode::ScrollMode;
use crate::pty_signals::SignalBadge;
use crate::pty_terminal::PtyTerminal;

fn terminal() -> PtyTerminal {
    PtyTerminal {
        state: ViewState::default(),
        termbuf: TermBuf::with_scrollback(40, 8, 100),
        session: None,
        base_title: "t".into(),
        title: "t".into(),
        osc_suffix: String::new(),
        prev_cols: 40,
        prev_rows: 8,
        exited: false,
        scroll_offset: 0,
        had_output: false,
        pinned_mode: false,
        pinned_bottom_hist: 0,
        cursor_area_lines: 3,
        scroll_mode: ScrollMode::default(),
        signals: Default::default(),
    }
}

/// Feed output the way `poll_and_feed` does: process, then fold the signals.
fn output(t: &mut PtyTerminal, bytes: &[u8]) {
    t.termbuf.process(bytes);
    t.fold_signals();
}

fn kiro(state: &str) -> Vec<u8> {
    format!("\x1b]7501;state={state}:app=kiro-cli\x07").into_bytes()
}

#[test]
fn no_signal_means_no_badge() {
    let mut t = terminal();
    output(&mut t, b"plain text\r\n");
    assert_eq!(t.signal_badge(), None);
}

#[test]
fn kiro_turn_goes_idle_working_done() {
    let mut t = terminal();
    output(&mut t, &kiro("idle"));
    assert_eq!(t.signal_badge(), Some(SignalBadge::Idle));
    output(&mut t, &kiro("working"));
    assert_eq!(t.signal_badge(), Some(SignalBadge::Working(None)));
    output(&mut t, &kiro("done"));
    assert_eq!(
        t.signal_badge(),
        Some(SignalBadge::Unread),
        "done while unfocused is unread"
    );
}

#[test]
fn done_while_focused_is_not_unread() {
    let mut t = terminal();
    t.state.set_focused(true);
    output(&mut t, &kiro("working"));
    output(&mut t, &kiro("done"));
    assert_eq!(t.signal_badge(), Some(SignalBadge::Idle));
}

#[test]
fn focusing_clears_unread() {
    let mut t = terminal();
    output(&mut t, &kiro("working"));
    output(&mut t, &kiro("done"));
    assert_eq!(t.signal_badge(), Some(SignalBadge::Unread));
    t.state.set_focused(true);
    t.settle_signals();
    assert_eq!(t.signal_badge(), Some(SignalBadge::Idle));
}

#[test]
fn working_again_clears_unseen_done() {
    let mut t = terminal();
    output(&mut t, &kiro("done"));
    output(&mut t, &kiro("working"));
    assert_eq!(t.signal_badge(), Some(SignalBadge::Working(None)));
}

#[test]
fn progress_percent_and_precedence() {
    let mut t = terminal();
    output(&mut t, b"\x1b]9;4;1;42\x07");
    assert_eq!(t.signal_badge(), Some(SignalBadge::Working(Some(42))));
    output(&mut t, b"\x1b]9;4;4;42\x07");
    assert_eq!(t.signal_badge(), Some(SignalBadge::NeedsInput));
    output(&mut t, b"\x1b]9;4;2\x07");
    assert_eq!(t.signal_badge(), Some(SignalBadge::Error));
    output(&mut t, b"\x1b]9;4;0\x07");
    assert_eq!(
        t.signal_badge(),
        Some(SignalBadge::Idle),
        "a program that reported progress is idle once it clears"
    );
}

#[test]
fn a_bare_clear_is_not_an_explicit_signal() {
    let mut t = terminal();
    output(&mut t, b"\x1b]9;4;0\x07");
    assert_eq!(t.signal_badge(), None);
}

#[test]
fn error_outranks_working() {
    let mut t = terminal();
    output(&mut t, &kiro("working"));
    output(&mut t, b"\x1b]9;4;2\x07");
    assert_eq!(t.signal_badge(), Some(SignalBadge::Error));
}

#[test]
fn shell_command_cycle_with_failure() {
    let mut t = terminal();
    output(&mut t, b"\x1b]133;A\x07$ \x1b]133;B\x07");
    assert_eq!(t.signal_badge(), Some(SignalBadge::Idle));
    output(&mut t, b"\x1b]133;C\x07");
    assert_eq!(t.signal_badge(), Some(SignalBadge::Working(None)));
    output(&mut t, b"\x1b]133;D;1\x07");
    assert_eq!(t.signal_badge(), Some(SignalBadge::Error));
    output(&mut t, b"\x1b]133;A\x07");
    assert_eq!(
        t.signal_badge(),
        Some(SignalBadge::Idle),
        "next prompt clears the failure"
    );
}

#[test]
fn successful_command_is_not_an_error() {
    let mut t = terminal();
    output(&mut t, b"\x1b]133;C\x07\x1b]133;D;0\x07");
    assert_eq!(t.signal_badge(), Some(SignalBadge::Idle));
}

#[test]
fn notifications_are_collected_once_and_counted_unread() {
    let mut t = terminal();
    output(&mut t, b"\x1b]9;one\x07\x1b]777;notify;Title;two\x07");
    assert_eq!(t.unread_signals(), 2);
    assert_eq!(t.signal_badge(), Some(SignalBadge::Unread));
    let mut got: Vec<(Option<String>, String)> = Vec::new();
    t.drain_notifications(&mut |title, body| got.push((title.map(str::to_string), body.to_string())));
    assert_eq!(
        got,
        vec![
            (None, "one".to_string()),
            (Some("Title".to_string()), "two".to_string())
        ]
    );
    let mut again = 0;
    t.drain_notifications(&mut |_, _| again += 1);
    assert_eq!(again, 0);
    assert_eq!(t.unread_signals(), 2, "draining does not mark them seen");
}

#[test]
fn bell_while_unfocused_is_unread() {
    let mut t = terminal();
    output(&mut t, b"\x07");
    assert_eq!(t.unread_signals(), 1);
    assert_eq!(t.signal_badge(), Some(SignalBadge::Unread));
}

#[test]
fn notification_while_focused_is_collected_but_not_unread() {
    let mut t = terminal();
    t.state.set_focused(true);
    output(&mut t, b"\x1b]9;hello\x07");
    assert_eq!(t.unread_signals(), 0);
    let mut n = 0;
    t.drain_notifications(&mut |_, _| n += 1);
    assert_eq!(n, 1);
}

#[test]
fn reported_cwd_is_kept() {
    let mut t = terminal();
    output(&mut t, b"\x1b]7;file://h/home/me/proj\x07");
    assert_eq!(t.reported_cwd(), Some("/home/me/proj"));
}

#[test]
fn signals_do_not_disturb_the_screen() {
    let mut t = terminal();
    output(&mut t, b"\x1b]7501;state=working\x07hello");
    let row: String = t
        .termbuf
        .grid_line(0)
        .map(|l| l.iter().map(|c| c.ch()).collect())
        .unwrap_or_default();
    assert!(row.starts_with("hello"), "row was {row:?}");
}

const ACTIVITY: &[u8] =
    b"\x1b]7501;state=working:msg=UnVubmluZyBDcmVhdGUgdGhlIG1hZGUtYnkta2lybyBmaWxl:app=kiro-cli\x07";
const BLOCKED: &[u8] = b"\x1b]7501;state=blocked:kind=permission:app=kiro-cli\x07";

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

#[test]
fn a_terminal_reports_whether_its_program_exited() {
    let mut t = terminal();
    assert!(!t.is_exited());
    t.exited = true;
    assert!(t.is_exited());
}
