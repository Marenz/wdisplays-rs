//! wlr-output-management protocol bindings.
//!
//! This module provides types and handlers for the wlr-output-management protocol,
//! which is used to manage virtual output layouts in Wayland compositors.

use wayland_backend::lib::wl_client::WlGlobal;
use wayland_client::protocol::{wl_list, wl_resource};
use wayland_client::WlDisplay;

/// Output transform enumeration.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WlOutputTransform {
    Normal,
    Flipped,
    Rotate90,
    FlippedRotate90,
    Rotate180,
    FlippedRotate180,
    Rotate270,
    FlippedRotate270,
}

impl WlOutputTransform {
    /// Creates a transform from a C enum value.
    pub fn from_c(value: i32) -> Option<Self> {
        match value {
            0 => Some(Self::Normal),
            1 => Some(Self::Flipped),
            2 => Some(Self::Rotate90),
            3 => Some(Self::FlippedRotate90),
            4 => Some(Self::Rotate180),
            5 => Some(Self::FlippedRotate180),
            6 => Some(Self::Rotate270),
            7 => Some(Self::FlippedRotate270),
            _ => None,
        }
    }

    /// Converts to a C enum value.
    pub fn to_c(self) -> i32 {
        match self {
            Self::Normal => 0,
            Self::Flipped => 1,
            Self::Rotate90 => 2,
            Self::FlippedRotate90 => 3,
            Self::Rotate180 => 4,
            Self::FlippedRotate180 => 5,
            Self::Rotate270 => 6,
            Self::FlippedRotate270 => 7,
        }
    }
}

/// Represents a virtual output in the compositor.
///
/// This is a wrapper around wl_output that provides additional metadata.
pub struct WlOutput {
    /// The underlying Wayland resource.
    pub resource: wl_resource::WlResource,
    /// Output name.
    pub name: String,
    /// Physical dimensions in millimeters.
    pub physical_width: i32,
    pub physical_height: i32,
    /// Sub-pixel arrangement.
    pub subpixel: String,
    /// Make (manufacturer).
    pub make: String,
    /// Model (product name).
    pub model: String,
    /// Transform.
    pub transform: WlOutputTransform,
    /// Current mode.
    pub current_mode: Option<Weak<ZwlrOutputModeV1>>,
    /// Scale factor.
    pub scale: f64,
    /// Position in virtual space.
    pub x: i32,
    pub y: i32,
    /// Whether this output is enabled.
    pub enabled: bool,
}

use std::sync::Weak;

/// Output state change callback.
pub struct OutputStateCallback {
    /// The output that changed.
    pub output: Weak<WlOutput>,
    /// New state (x, y).
    pub x: i32,
    pub y: i32,
}

/// Output geometry changed callback.
pub struct OutputGeometryCallback {
    /// The output that changed.
    pub output: Weak<WlOutput>,
    /// New physical dimensions.
    pub physical_width: i32,
    pub physical_height: i32,
    /// New scale factor.
    pub scale: f64,
}

/// Output mode changed callback.
pub struct OutputModeCallback {
    /// The output that changed.
    pub output: Weak<WlOutput>,
    /// New mode.
    pub mode: Weak<ZwlrOutputModeV1>,
}

/// Output ready callback.
pub struct OutputReadyCallback {
    /// The output that became ready.
    pub output: Weak<WlOutput>,
}

/// Output removal callback.
pub struct OutputRemoveCallback {
    /// The output that was removed.
    pub output: Weak<WlOutput>,
}

/// Global for zwlr_output_manager_v1.
pub type ZwlrOutputManagerV1 = WlGlobal<ZwlrOutputManagerV1Interface>;

/// Interface for zwlr_output_manager_v1.
pub struct ZwlrOutputManagerV1Interface {
    _private: (),
}

/// Global for zwlr_output_head_v1.
pub type ZwlrOutputHeadV1 = WlGlobal<ZwlrOutputHeadV1Interface>;

/// Interface for zwlr_output_head_v1.
pub struct ZwlrOutputHeadV1Interface {
    _private: (),
}

/// Global for zwlr_output_mode_v1.
pub type ZwlrOutputModeV1 = WlGlobal<ZwlrOutputModeV1Interface>;

/// Interface for zwlr_output_mode_v1.
pub struct ZwlrOutputModeV1Interface {
    _private: (),
}

impl<WlDisplay> WlDisplay {
    /// Creates a new zwlr_output_manager_v1 global.
    pub fn create_output_manager(&self) -> ZwlrOutputManagerV1 {
        // TODO: Implement actual creation
        unimplemented!()
    }

    /// Creates a new zwlr_output_head_v1 global.
    pub fn create_output_head(&self) -> ZwlrOutputHeadV1 {
        // TODO: Implement actual creation
        unimplemented!()
    }

    /// Creates a new zwlr_output_mode_v1 global.
    pub fn create_output_mode(&self) -> ZwlrOutputModeV1 {
        // TODO: Implement actual creation
        unimplemented!()
    }
}

/// XDG Output global for getting output names.
pub type ZxdgOutputV1 = WlGlobal<ZxdgOutputV1Interface>;

/// Interface for zxdg_output_v1.
pub struct ZxdgOutputV1Interface {
    _private: (),
}
