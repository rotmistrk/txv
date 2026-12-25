//! Additional TabPanel APIs: compat methods, by-ID, by-label.

use std::mem;

use txv_core::prelude::*;

use super::TabPanel;
use crate::tab_label::TabLabel;

impl TabPanel {
    /// Insert a tab at a specific index.
    pub fn insert_tab_at(&mut self, idx: usize, label: impl Into<TabLabel>, view: Box<dyn View>) {
        let pos = idx.min(self.tab_count());
        let gi = pos + 1; // group index
        self.bar_mut().insert_tab(pos, label);
        self.group.insert_at(gi, view);
        self.relayout();
    }

    /// Take (remove) a tab by index. Returns the view (alias for remove_tab).
    pub fn take_tab(&mut self, idx: usize) -> Option<Box<dyn View>> {
        self.remove_tab(idx)
    }

    /// Close the active tab. Returns the removed view.
    pub fn close_active(&mut self) -> Option<Box<dyn View>> {
        if self.tab_count() == 0 {
            return None;
        }
        self.remove_tab(self.bar().active_index())
    }

    /// Put `view` in tab `idx` instead of its current view, keeping the
    /// title, the position and the activity order. Returns the old view.
    pub fn replace_view(&mut self, idx: usize, view: Box<dyn View>) -> Option<Box<dyn View>> {
        if idx >= self.tab_count() {
            return None;
        }
        let gi = idx + 1;
        let active = idx == self.bar().active_index();
        let slot = self.group.child_mut(gi)?;
        if active {
            slot.unselect();
        }
        let old = mem::replace(slot, view);
        if active {
            self.set_active(idx);
        } else {
            self.group.set_child_visible(gi, false);
            self.relayout();
        }
        Some(old)
    }

    /// Check if a tab can be closed.
    pub fn can_close_tab(&self, idx: usize) -> CloseResult {
        let gi = idx + 1;
        match self.group.child(gi) {
            Some(v) => v.can_close(),
            None => CloseResult::Ok,
        }
    }

    /// Index of the least recently used tab.
    pub fn lru_index(&self) -> Option<usize> {
        self.bar().lru_order().last().copied()
    }

    /// Cycle to next tab.
    pub fn tab_next(&mut self) {
        if self.tab_count() > 1 {
            let next = (self.bar().active_index() + 1) % self.tab_count();
            self.set_active(next);
        }
    }

    /// Cycle to previous tab.
    pub fn tab_prev(&mut self) {
        if self.tab_count() > 1 {
            let prev = if self.bar().active_index() == 0 {
                self.tab_count() - 1
            } else {
                self.bar().active_index() - 1
            };
            self.set_active(prev);
        }
    }

    /// Access a child view immutably by tab index.
    pub fn view_at(&self, idx: usize) -> Option<&(dyn View + '_)> {
        let gi = idx + 1;
        self.group.child(gi).map(|v| v as &dyn View)
    }

    // --- By-ID APIs ---

    /// Find tab index by child ViewId.
    pub fn find_tab_by_id(&self, id: ViewId) -> Option<usize> {
        for i in 0..self.tab_count() {
            let gi = i + 1;
            if let Some(child) = self.group.child(gi) {
                if child.view_id() == id {
                    return Some(i);
                }
            }
        }
        None
    }

    /// Close a tab by its child's ViewId.
    pub fn close_tab_by_id(&mut self, id: ViewId) -> Option<Box<dyn View>> {
        let idx = self.find_tab_by_id(id)?;
        self.remove_tab(idx)
    }

    /// Focus (activate) a tab by its child's ViewId.
    pub fn focus_tab_by_id(&mut self, id: ViewId) -> bool {
        if let Some(idx) = self.find_tab_by_id(id) {
            self.set_active(idx);
            true
        } else {
            false
        }
    }

    /// Access a tab's view by its ViewId.
    pub fn tab_view_by_id(&mut self, id: ViewId) -> Option<&mut (dyn View + '_)> {
        let idx = self.find_tab_by_id(id)?;
        self.view_at_mut(idx)
    }

    // --- By-label APIs ---

    /// Index of the first tab with `label`.
    pub fn find_tab(&self, label: &TabLabel) -> Option<usize> {
        self.bar().find(label)
    }

    /// Close the first tab with `label`. True when there was one.
    pub fn close_tab(&mut self, label: &TabLabel) -> bool {
        match self.find_tab(label) {
            Some(idx) => self.remove_tab(idx).is_some(),
            None => false,
        }
    }

    /// Activate the first tab with `label`. True when there was one.
    pub fn focus_tab(&mut self, label: &TabLabel) -> bool {
        match self.find_tab(label) {
            Some(idx) => {
                self.set_active(idx);
                true
            }
            None => false,
        }
    }

    /// How many tabs are of `kind` (to number a new one: `Shell` `2`).
    pub fn count_kind(&self, kind: &str) -> usize {
        (0..self.tab_count())
            .filter_map(|i| self.bar().label(i))
            .filter(|l| l.is_kind(kind))
            .count()
    }

    /// Give the active tab a new name, keeping its kind (`None`: the kind alone).
    pub fn rename_active(&mut self, name: Option<&str>) {
        let idx = self.bar().active_index();
        if let Some(label) = self.bar().label(idx).map(|l| l.with_name(name)) {
            self.bar_mut().set_label(idx, label);
        }
    }

    /// Show every view's own title on its tab (a terminal's OSC title).
    pub(super) fn sync_titles(&mut self) {
        for idx in 0..self.tab_count() {
            let title = self.group.child(idx + 1).map(|c| c.subtitle().to_string());
            if let Some(title) = title {
                self.bar_mut().set_title(idx, title);
            }
        }
    }
}
