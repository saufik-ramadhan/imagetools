//! Application state and lifecycle management
//!
//! This module handles the core application state, event processing,
//! and mode switching for the TUI-based image editor.

pub mod app;
pub mod event;
pub mod state;

pub use app::Application;
pub use event::AppEvent;
pub use state::AppState;
