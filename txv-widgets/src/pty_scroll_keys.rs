//! `ScrollKeys` — which keys do what in a terminal tab's scroll mode.
//!
//! An application with its own key bindings supplies an implementation
//! (`PtyTerminal::set_scroll_keys`); keys it does not map go to the program.

use std::fmt;

use txv_core::event::{KeyCode, KeyEvent};

use crate::pty_scroll_action::ScrollAction;

/// Maps a key to a scroll-mode action, or None (the key is the program's).
pub trait ScrollKeys: Send + Sync + fmt::Debug {
    fn action(&self, key: &KeyEvent) -> Option<ScrollAction>;
}

/// Esc leaves; Up/Down a line, PgUp/PgDn a page, Home/End oldest/newest.
#[derive(Clone, Copy, Debug, Default)]
pub struct DefaultScrollKeys;

impl ScrollKeys for DefaultScrollKeys {
    fn action(&self, key: &KeyEvent) -> Option<ScrollAction> {
        match key.code() {
            KeyCode::Esc => Some(ScrollAction::Leave),
            KeyCode::Up => Some(ScrollAction::LineBack),
            KeyCode::Down => Some(ScrollAction::LineForward),
            KeyCode::PageUp => Some(ScrollAction::PageBack),
            KeyCode::PageDown => Some(ScrollAction::PageForward),
            KeyCode::Home => Some(ScrollAction::Oldest),
            KeyCode::End => Some(ScrollAction::Newest),
            _ => None,
        }
    }
}
