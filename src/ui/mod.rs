//! GTK UI implementation for wdisplays.
//!
//! This module provides the GTK-based user interface for the application,
//! including the main window, output list, configuration forms, and canvas.

pub mod app;
pub mod widgets;
pub mod forms;
pub mod canvas;

pub use app::*;
pub use widgets::*;
pub use forms::*;
pub use canvas::*;
