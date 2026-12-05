//! What happened to a key fed to `KeyPending`.

use super::key_seq::KeySeq;

/// The outcome of one key press against a bindings table.
#[derive(Debug, PartialEq, Eq)]
pub enum Feed<T> {
    /// A whole sequence matched: run this.
    Run(T),
    /// The keys so far start a sequence: wait for more.
    Pending,
    /// The keys (the pending prefix plus this key) are not bound.
    Unbound(KeySeq),
}
