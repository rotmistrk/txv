//! ScrollMode — the state of a terminal's scroll mode.

use std::sync::Arc;

use crate::pty_page_keys::PageKeys;
use crate::pty_scroll_keys::{DefaultScrollKeys, ScrollKeys};

/// Whether the terminal is in scroll mode, and what happened meanwhile.
#[derive(Clone, Debug)]
pub struct ScrollMode {
    pub(crate) active: bool,
    /// The program wrote output since scroll mode started.
    pub(crate) new_output: bool,
    pub(crate) page_keys: PageKeys,
    /// What keys do while scroll mode is on.
    pub(crate) keys: Arc<dyn ScrollKeys>,
}

impl Default for ScrollMode {
    fn default() -> Self {
        Self {
            active: false,
            new_output: false,
            page_keys: PageKeys::default(),
            keys: Arc::new(DefaultScrollKeys),
        }
    }
}
