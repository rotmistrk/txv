// Marker for mcp-lint: #[cfg(test)]
//! A command the backend produces (a focus change) reaches the app handler.

use crate::commands::CM_FOCUS_CHANGED;
use crate::event::Event;
use crate::program::Program;
use crate::run::MockBackend;
use crate::view::{HandleResult, View, ViewState};

struct Blank {
    state: ViewState,
}

impl View for Blank {
    crate::delegate_view_state!(state);
    fn draw(&mut self) {}
    fn handle(&mut self, _: &Event) -> HandleResult {
        HandleResult::Ignored
    }
}

fn blank() -> Box<dyn View> {
    Box::new(Blank {
        state: ViewState::default(),
    })
}

#[test]
fn a_focus_change_from_the_backend_reaches_the_handler() {
    let mut program = Program::new(blank(), blank());
    let mut backend = MockBackend::new(20, 5);
    backend.inject(Event::Command {
        id: CM_FOCUS_CHANGED,
        data: Some(Box::new(false)),
        broadcast: false,
    });
    let mut seen = Vec::new();
    program.run_cycles(
        &mut backend,
        &mut |ctx| {
            if ctx.command() == CM_FOCUS_CHANGED {
                seen.push(ctx.data().as_ref().and_then(|d| d.downcast_ref::<bool>()).copied());
            }
        },
        1,
    );
    assert_eq!(seen, [Some(false)]);
}
