//! The tab dropdown of a TabPanel: open, close, its entries and width.

use txv_core::prelude::*;

use super::tab_dropdown_source::TabDropdownSource;
use super::TabPanel;
use crate::dropdown_menu::{DropdownMenu, FilterMode, NumberMode, OpenSide};
use crate::tab_bar::TabBarMode;

impl TabPanel {
    /// Open the tab dropdown.
    pub fn open_dropdown(&mut self) {
        if self.dropdown_active {
            return;
        }
        let order = self.bar().display_order();
        let source = self.build_dropdown_source(&order);
        let number_mode = match self.bar().mode() {
            TabBarMode::Static | TabBarMode::Single => NumberMode::All,
            TabBarMode::Lru => NumberMode::SkipFirst,
        };
        let active = self.bar().active_index();
        let cursor_pos = order.iter().position(|&i| i == active).unwrap_or(0);
        let menu = DropdownMenu::new(source)
            .with_numbers(number_mode)
            .with_filter(FilterMode::Prefix)
            .with_open_side(OpenSide::Top)
            .with_border_style(palette().style(StyleId::DropdownBorder))
            .with_cursor(cursor_pos);
        let cr = self.content_rect();
        let w = self.dropdown_width().min(cr.w());
        let h = (order.len() as u16 + 1).min(cr.h());
        self.dropdown_order = order;
        self.group.insert(Box::new(menu));
        let idx = self.group.child_count() - 1;
        self.group.set_child_bounds(idx, Rect::new(cr.x() + 1, cr.y(), w, h));
        self.group.set_focused_index(idx);
        self.bar_mut().set_handle_keys(false);
        self.group.mark_dirty();
        self.dropdown_active = true;
    }

    fn build_dropdown_source(&self, order: &[usize]) -> TabDropdownSource {
        let faces = &self.bar().faces();
        TabDropdownSource::from_faces(order.iter().filter_map(|&i| faces.get(i)))
    }

    /// Close the tab dropdown (remove from group).
    pub fn close_dropdown(&mut self) {
        if self.dropdown_active {
            let idx = self.group.child_count() - 1;
            self.group.remove(idx);
            let gi = self.bar().active_index() + 1;
            self.group.set_focused_index(gi);
            self.bar_mut().set_handle_keys(true);
            self.group.mark_dirty();
            self.dropdown_active = false;
        }
    }

    /// Whether the dropdown is open.
    pub fn dropdown_open(&self) -> bool {
        self.dropdown_active
    }

    /// Wide enough for the widest tab text and badge.
    pub(super) fn dropdown_width(&self) -> u16 {
        let faces = &self.bar().faces();
        let max_text = faces
            .iter()
            .map(|f| f.text_without_badge().chars().count())
            .max()
            .unwrap_or(4);
        let max_badge_w = faces
            .iter()
            .filter_map(|f| f.badge.as_ref())
            .map(|b| b.chars().count())
            .max()
            .unwrap_or(0);
        let badge_w: usize = if max_badge_w > 0 || faces.iter().any(|f| f.dirty) {
            max_badge_w.max(1) + 1
        } else {
            0
        };
        (max_text + 3 + badge_w) as u16 + 2
    }
}
