//! wlr-output-management protocol bindings.
//!
//! This module provides types and handlers for the wlr-output-management protocol.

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
#[derive(Debug, Clone)]
pub struct WlOutput {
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
    /// Scale factor.
    pub scale: f64,
    /// Position in virtual space.
    pub x: i32,
    pub y: i32,
    /// Whether this output is enabled.
    pub enabled: bool,
}

impl Default for WlOutput {
    fn default() -> Self {
        Self {
            name: "default".to_string(),
            physical_width: 1920,
            physical_height: 1080,
            subpixel: "rgb".to_string(),
            make: "Unknown".to_string(),
            model: "Unknown".to_string(),
            transform: WlOutputTransform::Normal,
            scale: 1.0,
            x: 0,
            y: 0,
            enabled: true,
        }
    }
}

impl WlOutput {
    /// Creates a new output.
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            ..Default::default()
        }
    }
}

/// Output state change callback.
pub struct OutputStateCallback {
    /// New state (x, y).
    pub x: i32,
    pub y: i32,
}

/// Output geometry changed callback.
pub struct OutputGeometryCallback {
    /// New physical dimensions.
    pub physical_width: i32,
    pub physical_height: i32,
    /// New scale factor.
    pub scale: f64,
}

/// Output mode changed callback.
pub struct OutputModeCallback {
    /// New mode.
    pub width: i32,
    pub height: i32,
    pub refresh: u32,
}

/// Output ready callback.
pub struct OutputReadyCallback {}

/// Output removal callback.
pub struct OutputRemoveCallback {}

/// XDG Output for getting output names.
pub struct ZxdgOutputV1 {
    /// Output name.
    pub name: String,
}

impl ZxdgOutputV1 {
    /// Creates a new ZxdgOutputV1.
    pub fn new(name: impl Into<String>) -> Self {
        Self { name: name.into() }
    }
}
