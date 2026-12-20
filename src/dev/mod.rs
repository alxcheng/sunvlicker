//! Developer-only code, compiled into debug builds only (`main.rs` declares
//! this module under `#[cfg(debug_assertions)]`): the user's debug window and
//! feedback tickets, Claude's probe, and test scenes with test content.

pub mod debug_window;
pub mod probe;
pub mod scenes;
pub mod tickets;
