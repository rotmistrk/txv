//! `KeyBound` — a view whose keys are data.

use crate::view::HandleResult;

use super::action_meta::ActionMeta;

/// A view class that offers named actions and runs keys only through a
/// bindings table, so a binding is either refused or it is what runs.
pub trait KeyBound {
    /// The binding class name, e.g. `csv`, `tree`.
    fn binding_class() -> &'static str
    where
        Self: Sized;

    /// The actions keys can be bound to, with help text.
    fn actions() -> Vec<ActionMeta>
    where
        Self: Sized;

    /// The default bindings: (keys, action), e.g. `("C-w s", "split")`.
    fn default_keys() -> &'static [(&'static str, &'static str)]
    where
        Self: Sized;

    /// Run one of `actions()`. `Ignored` means the name is not an action here.
    fn run_action(&mut self, action: &str) -> HandleResult;
}
