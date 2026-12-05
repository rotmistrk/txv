//! Key bindings as data.
//!
//! A `KeyBindings` table maps key sequences (`C-q`, `C-w s`, `g g`) to
//! targets; a `KeyPending` collects the keys of a sequence between presses.
//! Views that implement `KeyBound` name their actions and dispatch keys only
//! through such a table, so configuration cannot be silently ignored: a
//! binding is either refused with a `BindError` or it is what runs.

mod action_meta;
mod bind_error;
mod bindings;
mod feed;
mod key_bound;
mod key_names;
mod key_pending;
mod key_seq;
mod key_spec;
mod lookup;

#[cfg(test)]
mod tests;

pub use action_meta::ActionMeta;
pub use bind_error::BindError;
pub use bindings::KeyBindings;
pub use feed::Feed;
pub use key_bound::KeyBound;
pub use key_pending::KeyPending;
pub use key_seq::KeySeq;
pub use key_spec::{format_key, normalize, parse_key};
pub use lookup::Lookup;
