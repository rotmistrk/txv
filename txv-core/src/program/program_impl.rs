//! Program — the TXV application runner.

use std::time::Duration;

use crate::buffer::Buffer;
use crate::cell::Style;
use crate::commands::{CM_QUIT, CM_REPAINT, CM_TICK};
use crate::event::Event;
use crate::geometry::Rect;
use crate::group::GroupState;
use crate::run::Backend;
use crate::view::{EventSink, HandleResult, View, ViewOptions};

use super::CommandContext;

/// The TXV application runner. Handles event loop, dispatch, draw.
pub struct Program {
    group: GroupState,
    sink: EventSink,
    quit_requested: bool,
    repaint_requested: bool,
}

impl Program {
    /// Create a new Program with a desktop and status bar.
    ///
    /// The status bar MUST have `preprocess: true` in its ViewOptions.
    /// The desktop is the focused child that receives normal events.
    pub fn new(status_bar: Box<dyn View>, desktop: Box<dyn View>) -> Self {
        let sink = EventSink::new();
        let mut group = GroupState::new(ViewOptions {
            focusable: true,
            ..ViewOptions::default()
        });
        group.set_sink(sink.clone());
        // Child 0: status bar (preprocess — sees keys first)
        group.insert(status_bar);
        // Child 1: desktop (focused — gets normal events)
        group.insert(desktop);
        group.set_focused_index(1);
        if let Some(child) = group.child_mut(1) {
            child.select();
        }

        Self {
            group,
            sink,
            quit_requested: false,
            repaint_requested: false,
        }
    }

    /// Run the application event loop.
    pub fn run<F>(&mut self, backend: &mut dyn Backend, mut handler: F)
    where
        F: FnMut(&mut CommandContext),
    {
        backend.enter();
        let (w, h) = backend.size();
        self.layout(w, h);

        loop {
            if self.group.any_dirty() {
                self.draw_and_flush(backend);
            }
            backend.set_cursor(self.group.cursor());

            self.poll_and_dispatch(backend);

            if self.drain_commands(&mut handler) {
                break;
            }
            if self.repaint_requested {
                self.repaint_requested = false;
                let (nw, nh) = backend.size();
                self.layout(nw, nh);
                backend.invalidate();
            }
        }

        backend.leave();
    }

    /// One event from the backend, for `run_cycles`: lay out on a resize; a
    /// command goes through the sink (views, then the app handler), as in `run()`.
    fn take_backend_event(&mut self, event: Event) {
        if let Event::Resize(nw, nh) = &event {
            self.layout(*nw, *nh);
        }
        if matches!(event, Event::Command { .. }) {
            self.sink.push(event);
        } else {
            self.group.dispatch(&event);
        }
    }

    fn poll_and_dispatch(&mut self, backend: &mut dyn Backend) {
        let Some(event) = backend.poll_event(Duration::from_millis(50)) else {
            self.group.dispatch(&Event::Tick);
            self.sink.push(Event::Command {
                id: CM_TICK,
                data: None,
                broadcast: false,
            });
            return;
        };
        if let Event::Resize(nw, nh) = event {
            self.coalesce_resize(backend, nw, nh);
        } else if matches!(event, Event::Command { .. }) {
            // A command from the backend (focus change) reaches the views and the app handler.
            self.sink.push(event);
        } else {
            self.group.dispatch(&event);
        }
    }

    fn coalesce_resize(&mut self, backend: &mut dyn Backend, mut nw: u16, mut nh: u16) {
        while let Some(next) = backend.poll_event(Duration::from_millis(0)) {
            if let Event::Resize(w2, h2) = next {
                nw = w2;
                nh = h2;
                continue;
            }
            self.layout(nw, nh);
            backend.invalidate();
            self.group.dispatch(&next);
            return;
        }
        self.layout(nw, nh);
        backend.invalidate();
    }

    /// Run exactly N iterations of the event loop (for testing).
    ///
    /// Same as `run()`: layout happens on the first call and on resize only,
    /// so views repaint only when they are dirty. A layout on every call
    /// would repaint everything and hide views that forget to mark
    /// themselves dirty.
    pub fn run_cycles(&mut self, backend: &mut dyn Backend, handler: &mut dyn FnMut(&mut CommandContext), n: usize) {
        let (w, h) = backend.size();
        if self.group.bounds() != Rect::new(0, 0, w, h) {
            self.layout(w, h);
        }

        for _ in 0..n {
            // Process all pending events. Like `run()`, draw after each one
            // before the next: a view created or changed by an event is drawn
            // before it sees a Tick.
            while let Some(event) = backend.poll_event(Duration::ZERO) {
                self.take_backend_event(event);

                if self.drain_commands(handler) {
                    self.draw_and_flush(backend);
                    return;
                }
                self.draw_if_dirty(backend);
            }

            // Tick — same as `run()`: Event::Tick to the views, then CM_TICK
            // to the app handler (background work is drained on CM_TICK).
            self.group.dispatch(&Event::Tick);
            self.sink.push(Event::Command {
                id: CM_TICK,
                data: None,
                broadcast: false,
            });
            self.drain_commands(handler);

            // Draw only what is dirty, as `run()` does.
            self.draw_if_dirty(backend);
            backend.set_cursor(self.group.cursor());
        }
    }

    fn draw_if_dirty(&mut self, backend: &mut dyn Backend) {
        if self.group.any_dirty() {
            self.draw_and_flush(backend);
        }
    }

    /// Drain the event sink, dispatch commands. Returns true if CM_QUIT received.
    fn drain_commands(&mut self, handler: &mut dyn FnMut(&mut CommandContext)) -> bool {
        loop {
            let events = self.sink.drain();
            if events.is_empty() {
                return false;
            }
            for ev in events {
                if self.process_single_event(ev, handler) {
                    return true;
                }
            }
        }
    }

    fn process_single_event(&mut self, ev: Event, handler: &mut dyn FnMut(&mut CommandContext)) -> bool {
        if let Event::Command { id, .. } = &ev {
            if *id == CM_QUIT {
                self.quit_requested = true;
                return true;
            }
            if *id == CM_REPAINT {
                self.repaint_requested = true;
                return false;
            }
        }
        if self.group.dispatch(&ev) == HandleResult::Consumed {
            return false;
        }
        if let Event::Command { id, ref data, .. } = ev {
            let desktop = &mut *self.group.children[1];
            let mut ctx = CommandContext {
                command: id,
                data,
                sink: &self.sink,
                desktop,
            };
            handler(&mut ctx);
        }
        false
    }

    fn draw_and_flush(&mut self, backend: &mut dyn Backend) {
        for child in &mut self.group.children {
            child.render();
        }
        self.group.buffer_mut().fill(' ', Style::default());
        // Safety: children (immutable) and buffer (mutable) are disjoint fields of GroupState.
        let buf_ptr = self.group.buffer_mut() as *mut Buffer;
        for (i, child) in self.group.children.iter().enumerate() {
            let (ox, oy) = self.group.origins.get(i).copied().unwrap_or((0, 0));
            unsafe {
                (*buf_ptr).blit(child.buffer(), ox, oy);
            }
        }
        self.group.mark_redrawn();
        for child in &mut self.group.children {
            child.mark_redrawn();
        }
        backend.flush(self.group.buffer());
    }

    /// Compute layout: desktop gets all but last row, status gets last row.
    fn layout(&mut self, w: u16, h: u16) {
        let full = Rect::new(0, 0, w, h);
        self.group.set_bounds(full);

        if h >= 2 {
            // Desktop: origin (0,0), size (w, h-1)
            self.group.set_child_origin(1, 0, 0);
            self.group.children[1].set_bounds(Rect::new(0, 0, w, h - 1));
            // Status bar: origin (0, h-1), size (w, 1)
            self.group.set_child_origin(0, 0, h - 1);
            self.group.children[0].set_bounds(Rect::new(0, 0, w, 1));
        } else {
            self.group.set_child_origin(1, 0, 0);
            self.group.children[1].set_bounds(full);
            self.group.set_child_origin(0, 0, 0);
            self.group.children[0].set_bounds(Rect::new(0, 0, 0, 0));
        }
    }

    /// Access the desktop view.
    pub fn desktop(&self) -> &dyn View {
        &*self.group.children[1]
    }

    pub fn desktop_mut(&mut self) -> &mut dyn View {
        &mut *self.group.children[1]
    }

    pub fn status_bar(&self) -> &dyn View {
        &*self.group.children[0]
    }

    pub fn status_bar_mut(&mut self) -> &mut dyn View {
        &mut *self.group.children[0]
    }

    /// Access the event sink (for external command injection).
    pub fn sink(&self) -> &EventSink {
        &self.sink
    }

    /// Insert a named child view (drawn on top in standard cycle).
    pub fn insert_named(&mut self, name: &str, child: Box<dyn View>) {
        self.group.insert_named(name, child);
    }

    /// Remove a named child view.
    pub fn remove_named(&mut self, name: &str) {
        self.group.remove_named(name);
    }

    /// Returns true if CM_QUIT was received during the last run_cycles.
    pub fn should_quit(&self) -> bool {
        self.quit_requested
    }
}
