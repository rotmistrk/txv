// Marker for mcp-lint: #[cfg(test)]
//! TabPanel by label: focus, close, rename, count of a kind, and each
//! view's own title shown on its tab.

use txv_core::prelude::*;

use crate::tab_bar::TabBarMode;
use crate::tab_label::TabLabel;
use crate::tab_panel::TabPanel;

/// A view with a title of its own (like a terminal's OSC title).
struct Titled {
    state: ViewState,
    title: String,
}

impl View for Titled {
    delegate_view_state!(state, override { subtitle });
    fn subtitle(&self) -> &str {
        &self.title
    }
    fn draw(&mut self) {}
    fn handle(&mut self, _: &Event) -> HandleResult {
        HandleResult::Ignored
    }
}

fn titled(title: &str) -> Box<dyn View> {
    Box::new(Titled {
        state: ViewState::default(),
        title: title.to_string(),
    })
}

fn panel() -> TabPanel {
    let mut panel = TabPanel::new(TabBarMode::Static);
    panel.insert_tab(TabLabel::named("Shell", "0"), titled("~/work"));
    panel.insert_tab(TabLabel::named("Shell", "1"), titled(""));
    panel.insert_tab("Log", titled(""));
    panel
}

#[test]
fn focus_and_close_by_label() {
    let mut panel = panel();
    assert!(panel.focus_tab(&TabLabel::named("Shell", "0")));
    assert_eq!(panel.active_index(), 0);
    assert!(panel.close_tab(&TabLabel::from("Log")));
    assert!(!panel.close_tab(&TabLabel::from("Log")));
    assert_eq!(panel.tab_count(), 2);
}

#[test]
fn rename_keeps_the_kind_and_counts_go_by_kind() {
    let mut panel = panel();
    assert_eq!(panel.count_kind("Shell"), 2);
    panel.set_active(1);
    panel.rename_active(Some("build"));
    assert_eq!(panel.tab_label(1), Some(&TabLabel::named("Shell", "build")));
    assert_eq!(panel.count_kind("Shell"), 2);
}

#[test]
fn every_tab_shows_its_views_title_after_a_tick() {
    let mut panel = panel();
    panel.set_active(2);
    panel.handle(&Event::Tick);
    assert_eq!(panel.bar().title(0), Some("~/work"), "inactive tabs too");
    assert_eq!(panel.bar().title(1), Some(""));
    assert_eq!(
        panel.tab_label(0),
        Some(&TabLabel::named("Shell", "0")),
        "the label stays"
    );
}
