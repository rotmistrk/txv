//! Typed signals a program in the terminal sends through OSC sequences and BEL.

/// What an agent waits for when it is blocked.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BlockedOn {
    /// Approval of a tool call (`kind=permission`).
    Permission,
    /// Anything else the user must do.
    Other,
}

/// What an agent or tool says it is doing (`OSC 7501`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AgentPhase {
    Idle,
    Working,
    Done,
    /// Waiting for the user (an approval prompt, a question).
    Blocked(BlockedOn),
}

/// Progress report (`OSC 9;4;state;percent`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProgressState {
    /// No progress to show.
    Clear,
    /// Normal progress, 0..=100.
    Percent(u8),
    /// Failed, optionally with the percent reached.
    Error(Option<u8>),
    /// Busy without a known end.
    Indeterminate,
    /// Waiting (for input), optionally with the percent reached.
    Paused(Option<u8>),
}

/// Shell-integration prompt marks (`OSC 133`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PromptMark {
    PromptStart,
    CommandStart,
    CommandExecuted,
    /// The command ended, with its exit status when known.
    CommandFinished(Option<u8>),
}

/// One thing the program in the terminal wants the host to know.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TermSignal {
    AgentState(AgentPhase),
    /// What the agent says it is doing now (`msg=` of `OSC 7501`, decoded).
    AgentActivity(String),
    Progress(ProgressState),
    Notify {
        title: Option<String>,
        body: String,
    },
    Prompt(PromptMark),
    /// Working directory, as a path.
    Cwd(String),
    Bell,
}
