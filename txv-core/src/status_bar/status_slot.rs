//! StatusSlot — builder for adding a child View to the StatusBar.

use crate::view::View;

use super::gravity::Gravity;
use super::hints::Hints;

/// Builder for adding a child to the StatusBar with layout hints.
pub struct StatusSlot {
    view: Box<dyn View>,
    priority: u8,
    stretch: u16,
    gravity: Gravity,
    min_width: Option<u16>,
}

impl StatusSlot {
    pub fn new(view: Box<dyn View>) -> Self {
        Self {
            view,
            priority: 5,
            stretch: 0,
            gravity: Gravity::Left,
            min_width: None,
        }
    }

    pub fn priority(mut self, p: u8) -> Self {
        self.priority = p;
        self
    }

    /// When the bar is too narrow, shrink this item down to `w` columns
    /// before hiding it (the item draws what fits in the width it gets).
    pub fn min_width(mut self, w: u16) -> Self {
        self.min_width = Some(w);
        self
    }

    /// Kept for API compatibility (ignored).
    pub fn max_width(self, _w: u16) -> Self {
        self
    }

    pub fn stretch(mut self, s: u16) -> Self {
        self.stretch = s;
        self
    }

    pub fn gravity(mut self, g: Gravity) -> Self {
        self.gravity = g;
        self
    }

    pub(super) fn take_view(self) -> (Box<dyn View>, Hints) {
        let natural_width = self.view.bounds().w();
        let hints = Hints {
            priority: self.priority,
            stretch: self.stretch,
            gravity: self.gravity,
            natural_width,
            min_width: self.min_width,
            allocated: natural_width,
            requested: natural_width,
        };
        (self.view, hints)
    }
}
