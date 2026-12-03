//! wdisplays - A graphical application for configuring displays in Wayland compositors.
//!
//! This is a Rust port of the original C implementation. It provides a GUI for
//! adjusting display settings including position, scale, rotation, and mode selection.

mod application;
pub use application::run;

mod compositor;
pub mod error;
mod identify;
pub mod protocol;
pub mod rendering;
pub mod state;
pub mod ui;
pub mod utils;

pub use error::WdError;
pub use state::WdState;
