//! The editor's bindable actions: name, help, and the command each runs.
//!
//! Key bindings (`default_keys*.rs`, or an application's own) name these
//! actions; nothing else maps keys to editor commands.

use super::action_list_edit::EDIT_ACTIONS;
use super::action_list_motion::MOTION_ACTIONS;
use super::command::Command;

/// How an action becomes a command.
#[derive(Clone, Copy, Debug)]
pub enum ActionKind {
    /// Always this command.
    Plain(fn() -> Command),
    /// Waits for one more character (`f x`, `r x`, `m a`).
    CharArg(fn(char) -> Command),
    /// With a count, go to that line (`12G`, `12gg`); without, this command.
    LineOr(fn() -> Command),
}

/// (name, help, kind).
pub type ActionDef = (&'static str, &'static str, ActionKind);

/// Every editor action: moving (and finding) first, then changing.
pub fn actions() -> impl Iterator<Item = &'static ActionDef> {
    MOTION_ACTIONS.iter().chain(EDIT_ACTIONS.iter())
}

/// The action named `name`.
pub fn find_action(name: &str) -> Option<ActionKind> {
    actions().find(|(n, _, _)| *n == name).map(|(_, _, kind)| *kind)
}
