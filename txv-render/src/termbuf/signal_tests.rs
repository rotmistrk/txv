// Marker for mcp-lint: #[cfg(test)]
//! OSC sequences programs send, parsed into `TermSignal`s.

use super::signal::{AgentPhase, ProgressState, PromptMark, TermSignal};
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

fn notify(title: Option<&str>, body: &str) -> TermSignal {
    TermSignal::Notify {
        title: title.map(str::to_string),
        body: body.to_string(),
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
fn progress_states() {
    let p = one;
    assert_eq!(p(b"\x1b]9;4;0\x07"), Some(TermSignal::Progress(ProgressState::Clear)));
    assert_eq!(p(b"\x1b]9;4\x07"), Some(TermSignal::Progress(ProgressState::Clear)));
    assert_eq!(
        p(b"\x1b]9;4;1;42\x07"),
        Some(TermSignal::Progress(ProgressState::Percent(42)))
    );
    assert_eq!(
        p(b"\x1b]9;4;2\x07"),
        Some(TermSignal::Progress(ProgressState::Error(None)))
    );
    assert_eq!(
        p(b"\x1b]9;4;2;75\x07"),
        Some(TermSignal::Progress(ProgressState::Error(Some(75))))
    );
    assert_eq!(
        p(b"\x1b]9;4;3\x07"),
        Some(TermSignal::Progress(ProgressState::Indeterminate))
    );
    assert_eq!(
        p(b"\x1b]9;4;4;25\x07"),
        Some(TermSignal::Progress(ProgressState::Paused(Some(25))))
    );
    assert_eq!(
        p(b"\x1b]9;4;4\x07"),
        Some(TermSignal::Progress(ProgressState::Paused(None)))
    );
}

#[test]
fn progress_percent_is_clamped_and_bad_numbers_ignored() {
    assert_eq!(
        one(b"\x1b]9;4;1;250\x07"),
        Some(TermSignal::Progress(ProgressState::Percent(100)))
    );
    assert!(signals(b"\x1b]9;4;1;abc\x07").is_empty());
    assert!(signals(b"\x1b]9;4;9\x07").is_empty());
    assert!(signals(b"\x1b]9;4;1\x07").is_empty());
}

#[test]
fn osc9_text_is_a_notification_but_progress_is_not() {
    assert_eq!(one(b"\x1b]9;Build finished\x07"), Some(notify(None, "Build finished")));
    assert_eq!(
        one(b"\x1b]9;4x is not progress\x07"),
        Some(notify(None, "4x is not progress"))
    );
}

#[test]
fn osc777_notify_has_title_and_body() {
    assert_eq!(
        one(b"\x1b]777;notify;Tests;42 passed\x07"),
        Some(notify(Some("Tests"), "42 passed"))
    );
    assert!(signals(b"\x1b]777;preexec\x07").is_empty());
}

#[test]
fn osc1337_notification_decodes_base64() {
    // "Finished" = RmluaXNoZWQ=, "Build" = QnVpbGQ=
    assert_eq!(
        one(b"\x1b]1337;Notification=title=QnVpbGQ=;message=RmluaXNoZWQ=\x07"),
        Some(notify(Some("Build"), "Finished"))
    );
    assert!(signals(b"\x1b]1337;Notification=message=!!!\x07").is_empty());
}

#[test]
fn notification_text_is_limited() {
    let long = "x".repeat(2000);
    let mut bytes = b"\x1b]9;".to_vec();
    bytes.extend(long.as_bytes());
    bytes.push(7);
    match one(&bytes) {
        Some(TermSignal::Notify { body, .. }) => assert_eq!(body.chars().count(), 512),
        other => panic!("expected a notification, got {other:?}"),
    }
}

#[test]
fn prompt_marks() {
    assert_eq!(
        one(b"\x1b]133;A\x07"),
        Some(TermSignal::Prompt(PromptMark::PromptStart))
    );
    assert_eq!(
        one(b"\x1b]133;B\x07"),
        Some(TermSignal::Prompt(PromptMark::CommandStart))
    );
    assert_eq!(
        one(b"\x1b]133;C\x07"),
        Some(TermSignal::Prompt(PromptMark::CommandExecuted))
    );
    assert_eq!(
        one(b"\x1b]133;D;3\x07"),
        Some(TermSignal::Prompt(PromptMark::CommandFinished(Some(3))))
    );
    assert_eq!(
        one(b"\x1b]133;D\x07"),
        Some(TermSignal::Prompt(PromptMark::CommandFinished(None)))
    );
    assert!(signals(b"\x1b]133;Z\x07").is_empty());
}

#[test]
fn working_directory_from_osc7_and_osc1337() {
    assert_eq!(
        one(b"\x1b]7;file://host/home/me/my%20dir\x07"),
        Some(TermSignal::Cwd("/home/me/my dir".to_string()))
    );
    assert_eq!(
        one(b"\x1b]1337;CurrentDir=/tmp/work\x07"),
        Some(TermSignal::Cwd("/tmp/work".to_string()))
    );
    assert!(signals(b"\x1b]7;not-a-url\x07").is_empty());
}

#[test]
fn bell_is_a_signal_but_an_osc_terminator_is_not() {
    assert_eq!(one(b"ding\x07"), Some(TermSignal::Bell));
    assert!(signals(b"\x1b]0;title\x07").is_empty());
    assert!(signals(b"\x1b]9;4;3\x07").len() == 1);
}

#[test]
fn unknown_osc_is_swallowed_and_never_drawn() {
    let mut t = TermBuf::new(40, 5);
    t.process(b"\x1b]12345;secret stuff\x07visible");
    let mut n = 0;
    t.drain_signals(&mut |_| n += 1);
    assert_eq!(n, 0);
    let row: String = t
        .grid_line(0)
        .map(|l| l.iter().map(|c| c.ch()).collect())
        .unwrap_or_default();
    assert!(row.starts_with("visible"), "row was {row:?}");
}

#[test]
fn title_sequences_still_set_the_title() {
    let mut t = TermBuf::new(40, 5);
    t.process(b"\x1b]2;my title\x07");
    assert_eq!(t.take_title().as_deref(), Some("my title"));
    let mut n = 0;
    t.drain_signals(&mut |_| n += 1);
    assert_eq!(n, 0);
}

#[test]
fn signals_arrive_in_order_and_drain_once() {
    let mut t = TermBuf::new(40, 5);
    t.process(b"\x1b]7501;state=working\x07\x1b]9;4;3\x07\x1b]7501;state=done\x07");
    let mut got = Vec::new();
    t.drain_signals(&mut |s| got.push(s));
    assert_eq!(
        got,
        vec![
            TermSignal::AgentState(AgentPhase::Working),
            TermSignal::Progress(ProgressState::Indeterminate),
            TermSignal::AgentState(AgentPhase::Done),
        ]
    );
    let mut again = 0;
    t.drain_signals(&mut |_| again += 1);
    assert_eq!(again, 0);
}

#[test]
fn sequences_split_across_chunks_are_still_parsed() {
    let mut t = TermBuf::new(40, 5);
    t.process(b"\x1b]7501;sta");
    t.process(b"te=working\x07");
    let mut got = Vec::new();
    t.drain_signals(&mut |s| got.push(s));
    assert_eq!(got, vec![TermSignal::AgentState(AgentPhase::Working)]);
}

#[test]
fn background_query_is_answered_only_when_configured() {
    let mut t = TermBuf::new(40, 5);
    t.process(b"\x1b]11;?\x07");
    assert!(t.drain_responses().is_empty());
    t.set_background_report(Some((0x12, 0x34, 0x56)));
    t.process(b"\x1b]11;?\x1b\\");
    let replies = t.drain_responses();
    assert_eq!(replies, vec![b"\x1b]11;rgb:1212/3434/5656\x1b\\".to_vec()]);
}

#[test]
fn background_set_request_is_not_a_query() {
    let mut t = TermBuf::new(40, 5);
    t.set_background_report(Some((1, 2, 3)));
    t.process(b"\x1b]11;rgb:ffff/0000/0000\x07");
    assert!(t.drain_responses().is_empty());
}

#[test]
fn background_color_reports_rgb_and_turns_off_for_other_colors() {
    use txv_core::cell::Color;
    let mut t = TermBuf::new(40, 5);
    t.set_background_color(Color::Rgb(0xff, 0, 0x10));
    t.process(b"\x1b]11;?\x07");
    assert_eq!(t.drain_responses(), vec![b"\x1b]11;rgb:ffff/0000/1010\x1b\\".to_vec()]);
    t.set_background_color(Color::Reset);
    t.process(b"\x1b]11;?\x07");
    assert!(t.drain_responses().is_empty());
}
