//! A key sequence: one key (`C-q`) or several pressed in turn (`C-w s`, `g g`).

use std::fmt;

use crate::event::KeyEvent;

use super::bind_error::BindError;
use super::key_spec::{format_key, normalize, parse_key};

/// Keys pressed in turn, normalized (see `key_spec::normalize`).
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct KeySeq {
    keys: Vec<KeyEvent>,
}

impl KeySeq {
    /// Parse keys separated by spaces: `C-w s`, `M-f N`, `F5`.
    pub fn parse(spec: &str) -> Result<Self, BindError> {
        let keys = spec.split_whitespace().map(parse_key).collect::<Result<Vec<_>, _>>()?;
        if keys.is_empty() {
            return Err(BindError::EmptySequence);
        }
        Ok(Self { keys })
    }

    /// A sequence of key events (normalized here).
    pub fn from_keys(keys: &[KeyEvent]) -> Self {
        Self {
            keys: keys.iter().map(|k| normalize(*k)).collect(),
        }
    }

    pub fn keys(&self) -> &[KeyEvent] {
        &self.keys
    }

    pub fn len(&self) -> usize {
        self.keys.len()
    }

    pub fn is_empty(&self) -> bool {
        self.keys.is_empty()
    }

    /// True when `self` is shorter than `other` and starts it.
    pub fn is_strict_prefix_of(&self, other: &[KeyEvent]) -> bool {
        self.keys.len() < other.len() && other.starts_with(&self.keys)
    }
}

impl fmt::Display for KeySeq {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let names: Vec<String> = self.keys.iter().map(format_key).collect();
        write!(f, "{}", names.join(" "))
    }
}
