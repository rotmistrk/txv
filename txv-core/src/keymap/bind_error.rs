//! Why a key binding was refused.

use std::fmt;

/// A refused `bind` / `unbind`. Every refusal is reported, never ignored.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum BindError {
    /// The key spec is not a key: the text as given.
    BadKey(String),
    /// No keys at all.
    EmptySequence,
    /// The new keys start a longer bound sequence (`new`, `bound`).
    PrefixOfBound(String, String),
    /// A bound shorter sequence starts the new keys (`new`, `bound`).
    ExtendsBound(String, String),
    /// Nothing is bound to these keys.
    NotBound(String),
}

impl fmt::Display for BindError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BadKey(spec) => write!(
                f,
                "bad key '{spec}' (examples: C-x, ctrl+x, M-S-Up, F5, PgDn, Space, g)"
            ),
            Self::EmptySequence => write!(f, "no keys given"),
            Self::PrefixOfBound(new, bound) => {
                write!(f, "'{new}' starts the bound sequence '{bound}'; unbind '{bound}' first")
            }
            Self::ExtendsBound(new, bound) => {
                write!(
                    f,
                    "'{bound}' is bound, so '{new}' can never be reached; unbind '{bound}' first"
                )
            }
            Self::NotBound(keys) => write!(f, "'{keys}' is not bound"),
        }
    }
}

impl std::error::Error for BindError {}
