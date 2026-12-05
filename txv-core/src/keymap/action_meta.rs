//! A bindable action: its name and what it does.

/// An action a view (or the application) offers to key bindings.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ActionMeta {
    name: String,
    description: String,
}

impl ActionMeta {
    pub fn new(name: impl Into<String>, description: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            description: description.into(),
        }
    }

    /// The name bindings use, e.g. `sort-column`.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// One line for the help, e.g. `Sort by the current column`.
    pub fn description(&self) -> &str {
        &self.description
    }
}
