//! LayoutCell — one character of an application-drawn line.

use txv_core::prelude::Style;

/// One character and its style. It takes as many columns as the character
/// is wide (CJK and emoji take 2).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LayoutCell {
    ch: char,
    style: Style,
}

impl LayoutCell {
    pub fn new(ch: char, style: Style) -> Self {
        Self { ch, style }
    }

    pub fn ch(&self) -> char {
        self.ch
    }

    pub fn style(&self) -> Style {
        self.style
    }
}
