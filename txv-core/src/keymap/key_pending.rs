//! `KeyPending` — the keys of a sequence typed so far (`C-w` before `s`).

use crate::event::KeyEvent;

use super::bindings::KeyBindings;
use super::feed::Feed;
use super::key_seq::KeySeq;
use super::lookup::Lookup;

/// Collects the keys of a multi-key sequence between presses.
#[derive(Clone, Debug, Default)]
pub struct KeyPending {
    keys: Vec<KeyEvent>,
}

impl KeyPending {
    pub fn new() -> Self {
        Self::default()
    }

    /// Add a key and look the keys so far up in `table`.
    pub fn feed<T: Clone>(&mut self, key: KeyEvent, table: &KeyBindings<T>) -> Feed<T> {
        self.keys.push(key);
        match table.lookup(&self.keys) {
            Lookup::Action(target) => {
                self.keys.clear();
                Feed::Run(target.clone())
            }
            Lookup::Prefix => Feed::Pending,
            Lookup::None => {
                let seq = KeySeq::from_keys(&self.keys);
                self.keys.clear();
                Feed::Unbound(seq)
            }
        }
    }

    /// The keys typed so far (empty when no sequence is in progress).
    pub fn keys(&self) -> &[KeyEvent] {
        &self.keys
    }

    pub fn is_pending(&self) -> bool {
        !self.keys.is_empty()
    }

    /// Drop the keys typed so far.
    pub fn cancel(&mut self) {
        self.keys.clear();
    }
}
