//! The answer to "what do these keys do?".

/// Result of looking keys up in a `KeyBindings` table.
#[derive(Debug, PartialEq, Eq)]
pub enum Lookup<'a, T> {
    /// The keys are bound to this target.
    Action(&'a T),
    /// The keys start a longer bound sequence: wait for the next key.
    Prefix,
    /// Nothing is bound to the keys.
    None,
}
