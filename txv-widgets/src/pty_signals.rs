//! What a terminal tab knows from the signals its program sent (OSC, bell).

use std::mem;

use txv_render::termbuf::{AgentPhase, BlockedOn, ProgressState, PromptMark, TermSignal};

/// Notifications kept while the host has not collected them.
const MAX_PENDING: usize = 32;

/// How a tab should look, from the signals seen. Highest precedence first.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SignalBadge {
    /// A progress error, or the last command failed.
    Error,
    /// Paused: the program waits for the user.
    NeedsInput,
    /// Working, with the percent when the program reports one.
    Working(Option<u8>),
    /// Finished or notified while the terminal was not focused.
    Unread,
    /// Explicitly idle.
    Idle,
}

/// Folded state of the signals one terminal received.
#[derive(Debug, Default)]
pub struct TerminalSignals {
    phase: Option<AgentPhase>,
    progress: Option<ProgressState>,
    command_running: bool,
    command_failed: bool,
    explicit: bool,
    done_unseen: bool,
    unread: usize,
    cwd: Option<String>,
    /// What the agent last said it is doing, until its turn ends.
    activity: Option<String>,
    pending: Vec<(Option<String>, String)>,
}

impl TerminalSignals {
    /// Fold one signal in. `focused`: the terminal has keyboard focus now.
    pub fn apply(&mut self, signal: TermSignal, focused: bool) {
        match signal {
            TermSignal::AgentState(phase) => self.agent_state(phase, focused),
            TermSignal::AgentActivity(text) => self.activity = Some(text),
            TermSignal::Progress(p) => self.progress_state(p),
            TermSignal::Notify { title, body } => self.notify(title, body, focused),
            TermSignal::Prompt(mark) => self.prompt(mark),
            TermSignal::Cwd(path) => self.cwd = Some(path),
            TermSignal::Bell => self.unread += usize::from(!focused),
        }
    }

    fn agent_state(&mut self, phase: AgentPhase, focused: bool) {
        self.explicit = true;
        let was_blocked = matches!(self.phase, Some(AgentPhase::Blocked(_)));
        self.phase = Some(phase);
        match phase {
            AgentPhase::Working => self.done_unseen = false,
            AgentPhase::Done => {
                self.done_unseen = !focused;
                self.activity = None;
            }
            AgentPhase::Idle => self.activity = None,
            AgentPhase::Blocked(on) if !was_blocked && !focused => self.notify_blocked(on),
            AgentPhase::Blocked(_) => {}
        }
    }

    /// Tell the user, who is looking elsewhere, that the agent waits for them.
    fn notify_blocked(&mut self, on: BlockedOn) {
        let what = match on {
            BlockedOn::Permission => "waiting for approval",
            BlockedOn::Other => "waiting for you",
        };
        let body = match &self.activity {
            Some(activity) => format!("{what}: {activity}"),
            None => what.to_string(),
        };
        self.notify(None, body, false);
    }

    fn progress_state(&mut self, p: ProgressState) {
        self.explicit |= p != ProgressState::Clear;
        self.progress = (p != ProgressState::Clear).then_some(p);
    }

    fn notify(&mut self, title: Option<String>, body: String, focused: bool) {
        if self.pending.len() >= MAX_PENDING {
            self.pending.remove(0);
        }
        self.pending.push((title, body));
        self.unread += usize::from(!focused);
    }

    fn prompt(&mut self, mark: PromptMark) {
        self.explicit = true;
        match mark {
            PromptMark::PromptStart | PromptMark::CommandStart => {
                self.command_running = false;
                self.command_failed = false;
            }
            PromptMark::CommandExecuted => {
                self.command_running = true;
                self.command_failed = false;
            }
            PromptMark::CommandFinished(status) => {
                self.command_running = false;
                self.command_failed = status.is_some_and(|s| s != 0);
            }
        }
    }

    /// The tab badge these signals call for; `None` when nothing explicit was seen.
    pub fn badge(&self) -> Option<SignalBadge> {
        if self.command_failed || matches!(self.progress, Some(ProgressState::Error(_))) {
            return Some(SignalBadge::Error);
        }
        if matches!(self.progress, Some(ProgressState::Paused(_))) || matches!(self.phase, Some(AgentPhase::Blocked(_)))
        {
            return Some(SignalBadge::NeedsInput);
        }
        if let Some(percent) = self.working() {
            return Some(SignalBadge::Working(percent));
        }
        if self.done_unseen || self.unread > 0 {
            return Some(SignalBadge::Unread);
        }
        self.explicit.then_some(SignalBadge::Idle)
    }

    /// `Some(percent)` while something is working (the percent may be unknown).
    fn working(&self) -> Option<Option<u8>> {
        match self.progress {
            Some(ProgressState::Percent(n)) => return Some(Some(n)),
            Some(ProgressState::Indeterminate) => return Some(None),
            _ => {}
        }
        let busy = self.phase == Some(AgentPhase::Working) || self.command_running;
        busy.then_some(None)
    }

    /// The terminal got focus: finished work and notifications count as seen.
    pub fn on_focus(&mut self) {
        self.done_unseen = false;
        self.unread = 0;
    }

    /// Unread notifications and bells since the terminal was last focused.
    pub fn unread(&self) -> usize {
        self.unread
    }

    /// What the agent last said it is doing (until its turn ends).
    pub fn activity(&self) -> Option<&str> {
        self.activity.as_deref()
    }

    /// Last working directory the program reported.
    pub fn cwd(&self) -> Option<&str> {
        self.cwd.as_deref()
    }

    /// Hand every notification not yet collected to `visitor`, oldest first.
    pub fn drain_notifications(&mut self, visitor: &mut dyn FnMut(Option<&str>, &str)) {
        for (title, body) in mem::take(&mut self.pending) {
            visitor(title.as_deref(), &body);
        }
    }
}
