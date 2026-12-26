//! TabBar — horizontal tab strip with powerline separators.
//!
//! Three modes: Single (one tab shown + count), Static (all visible, fixed),
//! LRU (active leftmost, rest by recency). Supports searchable dropdown,
//! M-digit switching, transparent fill, and configurable palette.

use txv_core::prelude::*;

mod badge_render_ctx;
mod display;
mod draw;
mod draw_colored;
mod draw_multi;
mod draw_multi_badge;
mod draw_multi_ctx;
mod draw_multi_emit;
mod draw_multi_seg_ctx;
mod dropdown;
mod face_columns;
mod tab_bar_fill;
mod tab_bar_palette;
mod tab_face;
mod tab_segment;
mod tab_style;
pub mod types;

pub(crate) use dropdown::mac_option_digit;
pub use tab_bar_fill::TabBarFill;
pub use tab_bar_palette::TabBarPalette;
pub use tab_style::TabStyle;
pub use types::TabBarMode;

pub(crate) use self::tab_face::TabFace;
use crate::tab_label::TabLabel;

/// The tab bar widget.
pub struct TabBar {
    pub(crate) state: ViewState,
    /// What each tab shows: label, view title, status, badge, dirty mark.
    pub(crate) faces: Vec<TabFace>,
    pub(crate) active: usize,
    pub(crate) lru_order: Vec<usize>,
    pub(crate) mode: TabBarMode,
    pub(crate) palette: TabBarPalette,
    pub(crate) fill: TabBarFill,
    pub(crate) focused: bool,
    pub(crate) scroll_offset: usize,
    pub(crate) handle_keys: bool,
}

impl TabBar {
    pub fn new(mode: TabBarMode) -> Self {
        Self {
            state: ViewState::new(ViewOptions::default()),
            faces: Vec::new(),
            active: 0,
            lru_order: Vec::new(),
            mode,
            palette: TabBarPalette::default(),
            fill: TabBarFill::default(),
            focused: false,
            scroll_offset: 0,
            handle_keys: true,
        }
    }

    pub fn set_palette(&mut self, palette: TabBarPalette) {
        self.palette = palette;
    }

    pub fn set_fill(&mut self, fill: TabBarFill) {
        self.fill = fill;
    }

    pub fn set_focused(&mut self, focused: bool) {
        self.focused = focused;
        self.state.mark_dirty();
    }

    pub fn set_handle_keys(&mut self, enabled: bool) {
        self.handle_keys = enabled;
    }

    pub fn handle_keys(&self) -> bool {
        self.handle_keys
    }

    pub fn add_tab(&mut self, label: impl Into<TabLabel>) {
        self.faces.push(TabFace::new(label.into()));
        self.lru_order.push(self.faces.len() - 1);
        self.state.mark_dirty();
    }

    pub fn insert_tab(&mut self, pos: usize, label: impl Into<TabLabel>) {
        self.faces.insert(pos, TabFace::new(label.into()));
        self.lru_order.push(pos);
        self.state.mark_dirty();
    }

    pub fn remove_tab(&mut self, idx: usize) {
        if idx >= self.faces.len() {
            return;
        }
        self.faces.remove(idx);
        self.lru_order.retain(|&i| i != idx);
        for v in &mut self.lru_order {
            if *v > idx {
                *v -= 1;
            }
        }
        // Keep `active` on the same tab: removing a tab to its left shifts it.
        // Removing the last tab while it is active moves to the new last tab.
        if self.active > 0 && (idx < self.active || self.active >= self.faces.len()) {
            self.active -= 1;
        }
        self.state.mark_dirty();
    }

    pub fn set_active(&mut self, idx: usize) {
        if idx < self.faces.len() {
            self.active = idx;
            self.touch_lru(idx);
            self.state.mark_dirty();
        }
    }

    pub fn active_index(&self) -> usize {
        self.active
    }

    pub fn tab_count(&self) -> usize {
        self.faces.len()
    }

    /// The label of tab `idx`.
    pub fn label(&self, idx: usize) -> Option<&TabLabel> {
        self.faces.get(idx).map(|f| &f.label)
    }

    /// The first tab with `label`.
    pub fn find(&self, label: &TabLabel) -> Option<usize> {
        self.faces.iter().position(|f| f.label == *label)
    }

    /// Every tab's face, in tab order (for the panel's dropdown).
    pub(crate) fn faces(&self) -> &[TabFace] {
        &self.faces
    }

    /// The view title shown on tab `idx` (see [`set_title`](Self::set_title)).
    pub fn title(&self, idx: usize) -> Option<&str> {
        self.faces.get(idx).map(|f| f.title.as_str())
    }

    /// The text tab `idx` shows, badge last (dropdowns, widths).
    pub fn text(&self, idx: usize) -> Option<String> {
        self.faces.get(idx).map(TabFace::text)
    }

    pub fn lru_order(&self) -> &[usize] {
        &self.lru_order
    }

    pub fn mode(&self) -> TabBarMode {
        self.mode
    }

    pub fn set_dirty(&mut self, idx: usize, is_dirty: bool) {
        self.update(idx, |f| &mut f.dirty, is_dirty);
    }

    /// Give tab `idx` another label (a rename).
    pub fn set_label(&mut self, idx: usize, label: TabLabel) {
        self.update(idx, |f| &mut f.label, label);
    }

    /// The view's own title, shown after the label (a terminal's OSC title).
    pub fn set_title(&mut self, idx: usize, title: impl Into<String>) {
        self.update(idx, |f| &mut f.title, title.into());
    }

    /// The application's word for the tab's state, shown before the badge.
    pub fn set_status(&mut self, idx: usize, status: impl Into<String>) {
        self.update(idx, |f| &mut f.status, status.into());
    }

    /// The status word's colour (`None`: the tab's own), e.g. the badge's.
    pub fn set_status_style(&mut self, idx: usize, style: Option<Style>) {
        self.update(idx, |f| &mut f.status_style, style);
    }

    /// Set a badge for a tab (e.g. activity indicator), drawn last.
    /// Use `glyphs().chrome.badge_busy()` etc. for standard glyphs.
    /// Pass `None` to clear.
    pub fn set_badge(&mut self, idx: usize, badge: Option<String>) {
        self.update(idx, |f| &mut f.badge, badge);
    }

    /// Set badge with a custom style (color). Pass `None` to clear.
    pub fn set_badge_styled(&mut self, idx: usize, badge: Option<String>, style: Option<Style>) {
        self.update(idx, |f| &mut f.badge, badge);
        self.update(idx, |f| &mut f.badge_style, style);
    }

    /// Set one part of tab `idx`'s face; redraw only when it changed.
    fn update<T: PartialEq>(&mut self, idx: usize, part: impl Fn(&mut TabFace) -> &mut T, value: T) {
        let Some(face) = self.faces.get_mut(idx) else {
            return;
        };
        let slot = part(face);
        if *slot != value {
            *slot = value;
            self.state.mark_dirty();
        }
    }

    fn touch_lru(&mut self, idx: usize) {
        self.lru_order.retain(|&i| i != idx);
        self.lru_order.insert(0, idx);
    }

    /// Background color of the active tab (for dropdown border matching).
    pub fn active_tab_bg(&self) -> Color {
        if self.focused {
            self.palette.active_focused.bg()
        } else {
            self.palette.active_unfocused.bg()
        }
    }
}

impl View for TabBar {
    delegate_view_state!(state, override { draw, handle, as_any_mut });

    fn draw(&mut self) {
        self.draw_bar();
    }

    fn handle(&mut self, event: &Event) -> HandleResult {
        self.handle_event(event)
    }

    fn as_any(&self) -> Option<&dyn std::any::Any> {
        Some(self)
    }

    fn as_any_mut(&mut self) -> Option<&mut dyn std::any::Any> {
        Some(self)
    }
}

#[cfg(test)]
mod face_tests;
#[cfg(test)]
#[path = "tests.rs"]
mod tests;
