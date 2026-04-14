//! wlr-layer-shell protocol bindings.
//!
//! This module provides types for the wlr-layer-shell protocol, which is used
//! to create overlay surfaces for displaying output information.

use std::os::unix::io::RawFd;

/// Global for zwlr_layer_shell_v1.
pub type ZwlrLayerShellV1 = ();

/// Interface for zwlr_layer_shell_v1.
pub struct ZwlrLayerShellV1Interface {
    _private: (),
}

/// Layer enumeration.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Layer {
    Background,
    Bottom,
    Top,
    Fullscreen,
}

impl Layer {
    /// Creates a layer from a C enum value.
    pub fn from_c(value: i32) -> Option<Self> {
        match value {
            0 => Some(Self::Background),
            1 => Some(Self::Bottom),
            2 => Some(Self::Top),
            3 => Some(Self::Fullscreen),
            _ => None,
        }
    }

    /// Converts to a C enum value.
    pub fn to_c(self) -> i32 {
        match self {
            Self::Background => 0,
            Self::Bottom => 1,
            Self::Top => 2,
            Self::Fullscreen => 3,
        }
    }
}

/// Request to create a layer surface.
pub struct ZwlrLayerSurfaceV1Request {
    /// Suggested layer.
    pub layer: Layer,
    /// Suggested namespace (e.g., "waybar", "fullscreen").
    pub namespace: String,
    /// Exclusive zone (deprecated).
    pub exclusive_zone: u32,
    /// Shaping mode.
    pub shaping: u32,
    /// Keyboard interactivity.
    pub keyboard_interactive: bool,
    /// Size constraints (deprecated).
    pub size_constraints: Option<SizeConstraints>,
}

/// Size constraints for a layer surface.
pub struct SizeConstraints {
    pub min_width: Option<u32>,
    pub max_width: Option<u32>,
    pub min_height: Option<u32>,
    pub max_height: Option<u32>,
}

/// Request to destroy a layer surface.
pub struct ZwlrLayerSurfaceV1Destroy {}

/// Request to set geometry.
pub struct ZwlrLayerSurfaceV1SetGeometry {
    /// Desired width.
    pub width: i32,
    /// Desired height.
    pub height: i32,
    /// Desired x position.
    pub x: i32,
    /// Desired y position.
    pub y: i32,
    /// Anchor (bitmask).
    pub anchor: u32,
    /// Exclusive (bitmask).
    pub exclusive: u32,
    /// Margin (top, right, bottom, left).
    pub margin: [i32; 4],
}

/// Request to set size constraints.
pub struct ZwlrLayerSurfaceV1SetSizeConstraints {
    pub min_width: Option<u32>,
    pub max_width: Option<u32>,
    pub min_height: Option<u32>,
    pub max_height: Option<u32>,
}

/// Request to set keyboard interactivity.
pub struct ZwlrLayerSurfaceV1SetKeyboardInteractivity {
    pub keyboard_interactive: bool,
}

/// Request to set anchor.
pub struct ZwlrLayerSurfaceV1SetAnchor {
    /// Anchor bitmask.
    pub anchor: u32,
    /// Exclusive bitmask.
    pub exclusive: u32,
    /// Margin (top, right, bottom, left).
    pub margin: [i32; 4],
}

/// Request to set exclusive zone.
pub struct ZwlrLayerSurfaceV1SetExclusiveZone {
    /// Exclusive bitmask.
    pub exclusive: u32,
    /// Margin (top, right, bottom, left).
    pub margin: [i32; 4],
}

/// Request to set shell surface.
pub struct ZwlrLayerSurfaceV1SetShellSurface {
    /// Shell surface to attach.
    pub shell_surface: RawFd,
}

/// Request to set input region.
pub struct ZwlrLayerSurfaceV1SetInputRegion {
    /// Input region surface.
    pub input_region: RawFd,
}

/// Request to set layer.
pub struct ZwlrLayerSurfaceV1SetLayer {
    /// Desired layer.
    pub layer: Layer,
}

/// Request to set namespace.
pub struct ZwlrLayerSurfaceV1SetNamespace {
    /// Desired namespace.
    pub namespace: String,
}

/// Request to set exclusive fullscreen.
pub struct ZwlrLayerSurfaceV1SetExclusiveFullscreen {
    /// Whether to set exclusive fullscreen.
    pub fullscreen: bool,
}

/// Request to set size.
pub struct ZwlrLayerSurfaceV1SetSize {
    /// Desired width.
    pub width: i32,
    /// Desired height.
    pub height: i32,
}

/// Request to set offset.
pub struct ZwlrLayerSurfaceV1SetOffset {
    /// X offset.
    pub x: i32,
    /// Y offset.
    pub y: i32,
}
