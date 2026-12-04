//! ScreenSwitch — a request from the escape parser to change screens.

/// What `CSI ? 1049/1047/47 h|l` asked for. Applied by TermBuf between
/// bytes, so the rest of the same output already goes to the new screen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum ScreenSwitch {
    /// Go to the alternate screen; it starts blank.
    Enter,
    /// Back to the main screen; `restore_cursor` for 1049.
    Leave { restore_cursor: bool },
}

impl ScreenSwitch {
    /// The switch for DEC private mode `mode` set (`on`) or reset.
    pub(super) fn for_mode(mode: u16, on: bool) -> Option<Self> {
        let cursor = mode == 1049;
        if !matches!(mode, 47 | 1047 | 1049) {
            return None;
        }
        Some(if on {
            Self::Enter
        } else {
            Self::Leave { restore_cursor: cursor }
        })
    }
}
