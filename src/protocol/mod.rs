//! Wayland protocol bindings for wdisplays.
//!
//! This module provides the necessary protocol bindings for interacting with
//! Wayland compositors that implement the wlr-output-management protocol.

pub mod layer_shell;
pub mod output;
pub mod screencopy;

// pub use output::{
//     zwlr_output_manager_v1,
//     zwlr_output_head_v1,
//     zwlr_output_mode_v1,
//     wl_output,
//     zxdg_output_v1,
// };
// pub use screencopy::{
//     zwlr_screencopy_manager_v1,
//     zwlr_screencopy_frame_v1,
// };
// pub use layer_shell::{
//     zwlr_layer_shell_v1,
//     zwlr_layer_surface_v1,
// };
