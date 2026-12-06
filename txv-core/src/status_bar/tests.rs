//! Layout tests: priority hiding and `min_width` shrinking.

use super::{StatusBar, StatusSlot};
use crate::event::Event;
use crate::geometry::Rect;
use crate::view::{HandleResult, View, ViewOptions, ViewState};

/// A status item with a fixed natural width.
struct Fixed {
    state: ViewState,
}

impl Fixed {
    fn boxed(w: u16) -> Box<dyn View> {
        let mut state = ViewState::new(ViewOptions::default());
        state.set_bounds(Rect::new(0, 0, w, 1));
        Box::new(Self { state })
    }
}

impl View for Fixed {
    crate::delegate_view_state!(state);
    fn draw(&mut self) {}
    fn handle(&mut self, _event: &Event) -> HandleResult {
        HandleResult::Ignored
    }
}

/// Bar with a high-priority 10-wide item and a low-priority 20-wide item.
fn bar(low_min: Option<u16>, width: u16) -> StatusBar {
    let mut bar = StatusBar::new();
    bar.add(StatusSlot::new(Fixed::boxed(10)).priority(9));
    let low = StatusSlot::new(Fixed::boxed(20)).priority(1);
    bar.add(match low_min {
        Some(m) => low.min_width(m),
        None => low,
    });
    bar.set_bounds(Rect::new(0, 0, width, 1));
    bar
}

fn widths(bar: &StatusBar) -> Vec<u16> {
    bar.child_widths()
}

#[test]
fn everything_fits() {
    assert_eq!(widths(&bar(Some(5), 40)), vec![10, 20]);
}

#[test]
fn without_min_width_low_item_hides() {
    assert_eq!(widths(&bar(None, 25)), vec![10, 0]);
}

#[test]
fn min_width_shrinks_before_hiding() {
    assert_eq!(widths(&bar(Some(5), 25)), vec![10, 15]);
}

#[test]
fn shrinks_only_down_to_min_then_hides() {
    assert_eq!(widths(&bar(Some(5), 14)), vec![10, 0]);
}

#[test]
fn shrinks_exactly_to_min() {
    assert_eq!(widths(&bar(Some(5), 15)), vec![10, 5]);
}

/// A 30-wide bar: labels (20, min 5, priority 4) and a prompt (stretch,
/// 4 wide while closed, priority 10).
fn bar_with_prompt() -> StatusBar {
    let mut bar = StatusBar::new();
    bar.add(StatusSlot::new(Fixed::boxed(20)).priority(4).min_width(5));
    bar.add(StatusSlot::new(Fixed::boxed(4)).priority(10).stretch(1));
    bar.set_bounds(Rect::new(0, 0, 30, 1));
    bar
}

/// The prompt sets itself `w` wide (it opened or closed), then the bar
/// lays out again (as after any event).
fn prompt_asks(bar: &mut StatusBar, w: u16) {
    if let Some(prompt) = bar.child_mut(1) {
        let b = prompt.bounds();
        prompt.set_bounds(Rect::new(b.x, b.y, w, 1));
    }
    bar.set_bounds(Rect::new(0, 0, 30, 1));
}

#[test]
fn a_closed_prompt_takes_what_is_left() {
    assert_eq!(widths(&bar_with_prompt()), vec![20, 10]);
}

#[test]
fn an_opened_prompt_makes_lower_priorities_shrink() {
    let mut bar = bar_with_prompt();
    prompt_asks(&mut bar, 22);
    assert_eq!(widths(&bar), vec![8, 22]);
    bar.set_bounds(Rect::new(0, 0, 30, 1));
    assert_eq!(widths(&bar), vec![8, 22], "it keeps asking until it changes");
    prompt_asks(&mut bar, 4);
    assert_eq!(widths(&bar), vec![20, 10], "closed again");
}
