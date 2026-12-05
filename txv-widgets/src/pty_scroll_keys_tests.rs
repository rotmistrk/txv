// Marker for mcp-lint: #[cfg(test)]
//! Scroll mode with the application's own keys (`set_scroll_keys`).

use std::sync::Arc;

use txv_core::prelude::*;

use crate::pty_scroll_action::ScrollAction;
use crate::pty_scroll_keys::ScrollKeys;
use crate::pty_scroll_mode_tests::{output, press, steps, terminal};

/// vi-like scroll keys: k / j a line, q leaves; nothing else.
#[derive(Debug)]
struct ViScroll;

impl ScrollKeys for ViScroll {
    fn action(&self, key: &KeyEvent) -> Option<ScrollAction> {
        match key.code() {
            KeyCode::Char('k') => Some(ScrollAction::LineBack),
            KeyCode::Char('j') => Some(ScrollAction::LineForward),
            KeyCode::Char('q') => Some(ScrollAction::Leave),
            _ => None,
        }
    }
}

#[test]
fn the_applications_keys_replace_the_default_ones() {
    let mut term = terminal(3, 500);
    output(&mut term, 0, 200);
    term.set_scroll_keys(Arc::new(ViScroll));
    term.toggle_scroll_mode();
    let live = steps(&mut term);
    press(&mut term, KeyCode::Char('k'));
    let back = steps(&mut term);
    assert_eq!(back[0] + 1, live[0], "k is one line back: {back:?}");
    press(&mut term, KeyCode::Up);
    assert_eq!(steps(&mut term), back, "Up is not a scroll key any more");
    press(&mut term, KeyCode::Char('j'));
    assert_eq!(steps(&mut term), live, "j is one line forward");
    press(&mut term, KeyCode::Char('q'));
    assert!(!term.in_scroll_mode(), "q leaves");
}
