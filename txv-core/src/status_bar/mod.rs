//! StatusBar module — Group with priority-based horizontal layout.

mod bar;
mod gravity;
mod hints;
mod layout;
mod status_slot;
#[cfg(test)]
mod tests;

pub use bar::StatusBar;
pub use gravity::Gravity;
pub use status_slot::StatusSlot;
