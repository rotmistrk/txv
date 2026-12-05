//! `KeyBindings` — the table from key sequences to what they run.

use std::mem;

use crate::event::KeyEvent;

use super::bind_error::BindError;
use super::key_seq::KeySeq;
use super::lookup::Lookup;

/// Key sequences bound to targets (an action name, a command, ...), in the
/// order they were bound. A sequence is never both bound and a prefix of
/// another bound sequence, so every binding can be reached.
#[derive(Clone, Debug)]
pub struct KeyBindings<T> {
    entries: Vec<(KeySeq, T)>,
}

impl<T> Default for KeyBindings<T> {
    fn default() -> Self {
        Self { entries: Vec::new() }
    }
}

impl<T> KeyBindings<T> {
    pub fn new() -> Self {
        Self::default()
    }

    /// Bind `seq` to `target`. Returns what it was bound to before, if anything.
    pub fn bind(&mut self, seq: KeySeq, target: T) -> Result<Option<T>, BindError> {
        if seq.is_empty() {
            return Err(BindError::EmptySequence);
        }
        self.check_prefix_conflicts(&seq)?;
        if let Some(slot) = self.entries.iter_mut().find(|(s, _)| *s == seq) {
            return Ok(Some(mem::replace(&mut slot.1, target)));
        }
        self.entries.push((seq, target));
        Ok(None)
    }

    fn check_prefix_conflicts(&self, seq: &KeySeq) -> Result<(), BindError> {
        for (bound, _) in &self.entries {
            if seq.is_strict_prefix_of(bound.keys()) {
                return Err(BindError::PrefixOfBound(seq.to_string(), bound.to_string()));
            }
            if bound.is_strict_prefix_of(seq.keys()) {
                return Err(BindError::ExtendsBound(seq.to_string(), bound.to_string()));
            }
        }
        Ok(())
    }

    /// Remove the binding of `seq`; returns its target.
    pub fn unbind(&mut self, seq: &KeySeq) -> Result<T, BindError> {
        let idx = self
            .entries
            .iter()
            .position(|(s, _)| s == seq)
            .ok_or_else(|| BindError::NotBound(seq.to_string()))?;
        Ok(self.entries.remove(idx).1)
    }

    /// What `keys` (pressed in turn) do.
    pub fn lookup(&self, keys: &[KeyEvent]) -> Lookup<'_, T> {
        let seq = KeySeq::from_keys(keys);
        if let Some((_, target)) = self.entries.iter().find(|(s, _)| *s == seq) {
            return Lookup::Action(target);
        }
        if self.entries.iter().any(|(s, _)| seq.is_strict_prefix_of(s.keys())) {
            return Lookup::Prefix;
        }
        Lookup::None
    }

    /// All bindings, in the order they were bound.
    pub fn entries(&self) -> impl Iterator<Item = (&KeySeq, &T)> {
        self.entries.iter().map(|(s, t)| (s, t))
    }

    /// Bindings that continue `prefix` (for a "C-w: s split  v vsplit" hint).
    pub fn continuations(&self, prefix: &[KeyEvent]) -> Vec<(&KeySeq, &T)> {
        let prefix = KeySeq::from_keys(prefix);
        self.entries()
            .filter(|(s, _)| prefix.is_strict_prefix_of(s.keys()))
            .collect()
    }

    /// The sequences bound to targets matching `pred` (e.g. one action).
    pub fn keys_for(&self, pred: impl Fn(&T) -> bool) -> Vec<&KeySeq> {
        self.entries().filter(|(_, t)| pred(t)).map(|(s, _)| s).collect()
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}
