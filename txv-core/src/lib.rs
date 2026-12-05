//! # txv-core
//!
//! Pure Rust TUI framework core. Zero external dependencies.
//! Defines the View trait, Group three-phase dispatch, Buffer, EventSink,
//! Backend trait, and the run loop.
//!
//! ## How to create a View
//!
//! ```rust
//! use txv_core::prelude::*;
//!
//! struct MyView {
//!     state: ViewState,
//! }
//!
//! impl View for MyView {
//!     delegate_view_state!(state);
//!
//!     fn draw(&mut self) {
//!         self.state.buffer_mut().print(0, 0, "Hello", Style::default());
//!     }
//!
//!     fn handle(
//!         &mut self,
//!         event: &Event,
//!     ) -> HandleResult {
//!         HandleResult::Ignored
//!     }
//! }
//! ```
//!
//! ## Overriding delegated methods
//!
//! When a widget needs custom behavior for some View methods, list them
//! in an `override` block. The macro generates everything except those:
//!
//! ```rust,ignore
//! impl View for MyContainer {
//!     delegate_view_state!(state, override { set_bounds, needs_redraw });
//!
//!     fn set_bounds(&mut self, r: Rect) {
//!         self.state.bounds = r;
//!         self.state.dirty = true;
//!         self.relayout_children();
//!     }
//!
//!     fn needs_redraw(&self) -> bool {
//!         self.state.dirty || self.child.needs_redraw()
//!     }
//!
//!     // draw() and handle() as usual...
//! }
//! ```

pub mod buffer;
mod buffer_images;
pub mod cell;
pub mod clip_entry;
pub mod clipboard_ring;
pub mod command_registry;
pub mod commands;
pub mod complete;
pub mod cursor;
pub mod dialog;
pub mod disambiguate;
pub mod event;
pub mod geometry;
pub mod glyphs;
pub mod group;
pub mod image;
pub mod key_help;
pub mod keymap;
pub mod message;
pub mod palette;
pub mod point;
pub mod program;
pub mod rect;
pub mod run;
pub mod shared_history;
pub mod status;
pub mod status_bar;
pub mod text;
pub mod view;
pub mod window;

/// Prelude — import everything needed to implement a View.
pub mod prelude {
    pub use crate::buffer::Buffer;
    pub use crate::cell::{Attrs, Cell, Color, Style};
    pub use crate::commands::*;
    pub use crate::complete::{Completer, Completion, CompletionVisitor};
    pub use crate::cursor::{CursorRequest, CursorShape};
    pub use crate::dialog::DialogState;
    pub use crate::event::{CommandId, Event, KeyCode, KeyEvent, KeyMod, MouseAction, MouseButton, MouseEvent};
    pub use crate::geometry::{Point, Rect};
    pub use crate::glyphs::{glyphs, set_glyphs, GlyphSet, GlyphTier};
    pub use crate::group::GroupState;
    pub use crate::image::{ImageData, ImagePlacement, ImageTransform};
    pub use crate::message::{Message, MsgLevel};
    pub use crate::palette::{palette, set_palette, DerivedPalette, Palette, PaletteStyle, StyleId, ThemeMode};
    pub use crate::run::{run, run_cycles, Backend, MockBackend};
    pub use crate::status::{ActiveItem, Gravity, StatusBarItem, VisibleItem};
    pub use crate::text::{display_char_width, display_width, visual_positions};
    pub use crate::view::{CloseResult, EventSink, HandleResult, View, ViewId, ViewOptions, ViewState};
    pub use crate::window::{FrameStyle, WindowState};

    // Re-export macros (they are already at crate root via #[macro_export])
    pub use crate::{
        delegate_dialog_state, delegate_group_state, delegate_view, delegate_view_state, delegate_window_state,
    };
}
