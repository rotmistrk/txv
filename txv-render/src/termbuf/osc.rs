//! Parse OSC sequences into events. Pure functions: bytes in, event out.

use super::base64;
use super::signal::{AgentPhase, BlockedOn, ProgressState, PromptMark, TermSignal};

/// Longest notification text kept, in characters.
const MAX_TEXT_CHARS: usize = 512;

/// What one OSC sequence means to the terminal buffer.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum OscEvent {
    Title(String),
    Signal(TermSignal),
    /// `OSC 11;?`: the program asks for the background colour.
    BackgroundQuery,
    /// `OSC 7501`: an agent state, with what it is doing when it says.
    Agent {
        phase: AgentPhase,
        message: Option<String>,
    },
}

/// Parse the `;`-separated parameters of one OSC sequence.
pub(super) fn parse_osc(params: &[&[u8]]) -> Option<OscEvent> {
    let (cmd, args) = params.split_first()?;
    match *cmd {
        b"0" | b"2" => title(args),
        b"7" => cwd_from_url(args),
        b"9" => osc9(args),
        b"11" => background_query(args),
        b"133" => prompt_mark(args),
        b"777" => osc777(args),
        b"1337" => osc1337(args),
        b"7501" => agent_state(args),
        _ => None,
    }
}

fn signal(s: TermSignal) -> Option<OscEvent> {
    Some(OscEvent::Signal(s))
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

fn limited(s: &str) -> String {
    s.chars().take(MAX_TEXT_CHARS).collect()
}

fn number(bytes: &[u8]) -> Option<u16> {
    text(bytes).parse::<u16>().ok()
}

fn title(args: &[&[u8]]) -> Option<OscEvent> {
    args.first().map(|t| OscEvent::Title(text(t)))
}

fn background_query(args: &[&[u8]]) -> Option<OscEvent> {
    match args.first() {
        Some(&b"?") => Some(OscEvent::BackgroundQuery),
        _ => None,
    }
}

fn agent_state(args: &[&[u8]]) -> Option<OscEvent> {
    let value = text(args.first()?);
    let field = |key: &str| value.split(':').find_map(|kv| kv.strip_prefix(key));
    let phase = match field("state=") {
        Some("idle") => AgentPhase::Idle,
        Some("working") => AgentPhase::Working,
        Some("done") => AgentPhase::Done,
        Some("blocked") if field("kind=") == Some("permission") => AgentPhase::Blocked(BlockedOn::Permission),
        Some("blocked") => AgentPhase::Blocked(BlockedOn::Other),
        _ => return None,
    };
    let message = field("msg=")
        .and_then(|m| base64::decode(m.as_bytes()))
        .map(|bytes| limited(&text(&bytes)))
        .filter(|m| !m.is_empty());
    Some(OscEvent::Agent { phase, message })
}

fn osc9(args: &[&[u8]]) -> Option<OscEvent> {
    if args.first() == Some(&&b"4"[..]) {
        return progress(&args[1..]);
    }
    let body = limited(&joined(args));
    if body.is_empty() {
        return None;
    }
    signal(TermSignal::Notify { title: None, body })
}

fn joined(args: &[&[u8]]) -> String {
    let parts: Vec<String> = args.iter().map(|a| text(a)).collect();
    parts.join(";")
}

fn progress(args: &[&[u8]]) -> Option<OscEvent> {
    let Some(state) = args.first() else {
        return signal(TermSignal::Progress(ProgressState::Clear));
    };
    let percent = match args.get(1) {
        Some(p) => match number(p) {
            Some(n) => Some(n.min(100) as u8),
            None => return None,
        },
        None => None,
    };
    let parsed = match *state {
        b"0" => Some(ProgressState::Clear),
        b"1" => percent.map(ProgressState::Percent),
        b"2" => Some(ProgressState::Error(percent)),
        b"3" => Some(ProgressState::Indeterminate),
        b"4" => Some(ProgressState::Paused(percent)),
        _ => None,
    };
    parsed.and_then(|p| signal(TermSignal::Progress(p)))
}

fn osc777(args: &[&[u8]]) -> Option<OscEvent> {
    if args.first() != Some(&&b"notify"[..]) {
        return None;
    }
    let title = args.get(1).map(|t| limited(&text(t)));
    let body = limited(&joined(args.get(2..).unwrap_or(&[])));
    if body.is_empty() && title.as_deref().unwrap_or("").is_empty() {
        return None;
    }
    signal(TermSignal::Notify {
        title: title.filter(|t| !t.is_empty()),
        body,
    })
}

fn osc1337(args: &[&[u8]]) -> Option<OscEvent> {
    let first = args.first()?;
    let first = text(first);
    if let Some(path) = first.strip_prefix("CurrentDir=") {
        return signal(TermSignal::Cwd(path.to_string()));
    }
    let rest = first.strip_prefix("Notification=")?;
    let mut pairs = vec![rest.to_string()];
    pairs.extend(args[1..].iter().map(|a| text(a)));
    notification(&pairs)
}

fn notification(pairs: &[String]) -> Option<OscEvent> {
    let mut title = None;
    let mut body = None;
    for pair in pairs {
        let Some((key, value)) = pair.split_once('=') else {
            continue;
        };
        let bytes = base64::decode(value.as_bytes())?;
        let decoded = limited(&text(&bytes));
        match key {
            "title" => title = Some(decoded),
            "message" => body = Some(decoded),
            _ => {}
        }
    }
    body.map(|body| OscEvent::Signal(TermSignal::Notify { title, body }))
}

fn prompt_mark(args: &[&[u8]]) -> Option<OscEvent> {
    let mark = match args.first() {
        Some(&b"A") => PromptMark::PromptStart,
        Some(&b"B") => PromptMark::CommandStart,
        Some(&b"C") => PromptMark::CommandExecuted,
        Some(&b"D") => PromptMark::CommandFinished(exit_status(args.get(1))),
        _ => return None,
    };
    signal(TermSignal::Prompt(mark))
}

fn exit_status(arg: Option<&&[u8]>) -> Option<u8> {
    arg.and_then(|a| number(a)).map(|n| n.min(255) as u8)
}

fn cwd_from_url(args: &[&[u8]]) -> Option<OscEvent> {
    let url = args.first()?;
    let url = text(url);
    let rest = url.strip_prefix("file://")?;
    let slash = rest.find('/')?;
    signal(TermSignal::Cwd(percent_decode(&rest[slash..])))
}

fn percent_decode(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        match hex_pair(bytes, i) {
            Some(b) if bytes[i] == b'%' => {
                out.push(b);
                i += 3;
            }
            _ => {
                out.push(bytes[i]);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn hex_pair(bytes: &[u8], at: usize) -> Option<u8> {
    let hi = bytes.get(at + 1).and_then(|b| (*b as char).to_digit(16));
    let lo = bytes.get(at + 2).and_then(|b| (*b as char).to_digit(16));
    match (hi, lo) {
        (Some(h), Some(l)) => Some((h * 16 + l) as u8),
        _ => None,
    }
}
