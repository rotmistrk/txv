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
