//! ScrollMode — the state of a terminal's scroll mode.

use crate::pty_page_keys::PageKeys;

/// Whether the terminal is in scroll mode, and what happened meanwhile.
#[derive(Clone, Copy, Debug, Default)]
pub struct ScrollMode {
    pub(crate) active: bool,
    /// The program wrote output since scroll mode started.
    pub(crate) new_output: bool,
    pub(crate) page_keys: PageKeys,
}
