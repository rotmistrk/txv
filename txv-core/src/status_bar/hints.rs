//! Layout hints for a StatusBar child.

use super::gravity::Gravity;

/// Private storage for layout hints alongside each child.
pub(super) struct Hints {
    pub(super) priority: u8,
    pub(super) stretch: u16,
    pub(super) gravity: Gravity,
    /// Width captured at insertion (child's natural size).
    pub(super) natural_width: u16,
    /// Shrink down to this width before hiding (`StatusSlot::min_width`).
    pub(super) min_width: Option<u16>,
    /// The width the bar last gave the child.
    pub(super) allocated: u16,
    /// The width the child last set itself (it differed from `allocated`):
    /// what a stretch child asks for, e.g. a prompt that opened.
    pub(super) requested: u16,
}
