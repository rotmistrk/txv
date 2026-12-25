// Marker for mcp-lint: #[cfg(test)]
//! Swapping the view of a tab in place.

use txv_core::prelude::*;

use crate::tab_bar::TabBarMode;
use crate::tab_panel::TabPanel;

struct Named {
    state: ViewState,
    name: &'static str,
}

impl View for Named {
    delegate_view_state!(state, override { title });
    fn title(&self) -> &str {
        self.name
    }
    fn draw(&mut self) {}
    fn handle(&mut self, _: &Event) -> HandleResult {
        HandleResult::Ignored
    }
}

fn named(name: &'static str) -> Box<dyn View> {
    Box::new(Named {
        state: ViewState::default(),
        name,
    })
}

fn panel() -> TabPanel {
    let mut p = TabPanel::new(TabBarMode::Lru);
    p.set_bounds(Rect::new(0, 0, 40, 10));
    p.insert_tab("A", named("a1"));
    p.insert_tab("B", named("b1"));
    p
}

#[test]
fn the_tab_keeps_its_title_and_position_and_gets_the_new_view() {
    let mut p = panel();
    let old = p.replace_view(0, named("a2"));
    assert_eq!(old.map(|v| v.title().to_string()).as_deref(), Some("a1"));
    assert_eq!(p.tab_label(0).map(|l| l.kind()), Some("A"));
    assert_eq!(p.tab_count(), 2);
    assert_eq!(p.view_at(0).map(|v| v.title().to_string()).as_deref(), Some("a2"));
    assert_eq!(p.active_index(), 1, "the active tab does not change");
}

#[test]
fn replacing_the_active_tab_shows_the_new_view() {
    let mut p = panel();
    p.replace_view(1, named("b2"));
    assert_eq!(p.active_index(), 1);
    assert_eq!(p.active_child().map(|v| v.title().to_string()).as_deref(), Some("b2"));
    let bounds = p.active_child().map(|v| v.bounds()).unwrap_or_default();
    assert!(bounds.w() > 0 && bounds.h() > 0, "laid out: {bounds:?}");
}

#[test]
fn a_tab_that_does_not_exist_is_not_replaced() {
    let mut p = panel();
    assert!(p.replace_view(5, named("x")).is_none());
    assert_eq!(p.tab_count(), 2);
}
