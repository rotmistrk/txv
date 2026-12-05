//! What a key does in a terminal tab's scroll mode.

/// A scroll-mode action (bound to keys by `ScrollKeys`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScrollAction {
    /// Leave scroll mode.
    Leave,
    /// One line toward older history.
    LineBack,
    /// One line toward newer output.
    LineForward,
    /// One page toward older history.
    PageBack,
    /// One page toward newer output.
    PageForward,
    /// The oldest line kept.
    Oldest,
    /// The newest output.
    Newest,
}
