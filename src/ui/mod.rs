//! GTK UI implementation for wdisplays.
//!
//! This module provides the GTK-based user interface for the application,
//! including the main window, output list, configuration forms, and canvas.

pub mod app;
pub mod canvas;
pub mod forms;
pub mod widgets;

pub use app::*;
pub use canvas::*;
pub use forms::*;
pub use widgets::*;
