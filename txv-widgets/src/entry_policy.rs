//! EntryPolicy — which file tree entries are shown, skipped or hidden.
//!
//! An application decides, per root, what the tree lists: a skipped entry
//! (build output, caches) stays listed and can be opened by hand, but is
//! drawn apart and never loaded on its own (filtering does not descend
//! into it); a hidden entry is not listed.

use std::path::Path;

/// How the tree treats one entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EntryKind {
    Shown,
    Skipped,
    Hidden,
}

/// Classifies entries below a root.
pub trait EntryPolicy: Send {
    /// How to treat `path`, which is below `root`.
    fn kind(&self, root: &Path, path: &Path) -> EntryKind;

    /// How deep the tree may load below `root` on its own (filtering);
    /// `None`: the tree's own cap.
    fn load_depth(&self, _root: &Path) -> Option<usize> {
        None
    }
}

#[cfg(test)]
#[path = "entry_policy_tests.rs"]
mod tests;
