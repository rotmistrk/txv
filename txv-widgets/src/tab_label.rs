//! TabLabel — what a tab is, as the application names it: a kind and an
//! optional name (`Shell` `0`, `Editor` `main.rs`, `Files`).
//!
//! The label identifies a tab: find, focus and close go by label. It is
//! built by the application and never taken apart from drawn text: the tab
//! bar builds what it shows from the label, the view's title, a status and
//! a badge.

/// The kind and the name of a tab.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct TabLabel {
    kind: String,
    name: Option<String>,
}

impl TabLabel {
    /// A tab known by its kind alone (`Files`, `Log`).
    pub fn new(kind: impl Into<String>) -> Self {
        Self {
            kind: kind.into(),
            name: None,
        }
    }

    /// A tab of `kind` called `name` (`Shell` `0`).
    pub fn named(kind: impl Into<String>, name: impl Into<String>) -> Self {
        Self {
            kind: kind.into(),
            name: Some(name.into()),
        }
    }

    pub fn kind(&self) -> &str {
        &self.kind
    }

    pub fn name(&self) -> Option<&str> {
        self.name.as_deref()
    }

    /// The same kind with another name (`None`: the kind alone).
    pub fn with_name(&self, name: Option<&str>) -> Self {
        Self {
            kind: self.kind.clone(),
            name: name.map(str::to_string),
        }
    }

    /// True when this label is of `kind`.
    pub fn is_kind(&self, kind: &str) -> bool {
        self.kind == kind
    }
}

/// A label of the kind alone; the text is taken whole, never split.
impl From<&str> for TabLabel {
    fn from(kind: &str) -> Self {
        Self::new(kind)
    }
}

/// A label of the kind alone; the text is taken whole, never split.
impl From<String> for TabLabel {
    fn from(kind: String) -> Self {
        Self::new(kind)
    }
}

impl From<&TabLabel> for TabLabel {
    fn from(label: &TabLabel) -> Self {
        label.clone()
    }
}
