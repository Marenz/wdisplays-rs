//! wlr-screencopy protocol bindings.
//!
//! This module provides types for the wlr-screencopy protocol, which is used
//! to capture frames from outputs for display in the application.

use std::os::unix::io::RawFd;

/// Global for zwlr_screencopy_manager_v1.
pub type ZwlrScreencopyManagerV1 = ();

/// Interface for zwlr_screencopy_manager_v1.
pub struct ZwlrScreencopyManagerV1Interface {
    _private: (),
}

/// Request to start a frame capture.
pub struct ZwlrScreencopyFrameRequestV1 {
    /// Output to capture.
    pub output: i32,
    /// x coordinate.
    pub x: i32,
    /// y coordinate.
    pub y: i32,
    /// Width in pixels.
    pub width: u32,
    /// Height in pixels.
    pub height: u32,
    /// Timeout in milliseconds.
    pub timeout_ms: u32,
    /// Flags (e.g., allow_blank).
    pub flags: u32,
}

/// Frame data from a capture request.
pub struct ZwlrScreencopyFrameV1 {
    /// Raw framebuffer data file descriptor.
    pub framebuffer: RawFd,
    /// Size of the frame data.
    pub size: usize,
    /// Buffer stride (bytes per row).
    pub stride: usize,
    /// Pixel format (e.g., "BGRA", "RGBx").
    pub format: String,
}

impl ZwlrScreencopyFrameV1 {
    /// Creates a new frame from raw data.
    pub fn new(framebuffer: RawFd, size: usize, stride: usize, format: String) -> Self {
        Self {
            framebuffer,
            size,
            stride,
            format,
        }
    }
}

/// Request to destroy a frame.
pub struct ZwlrScreencopyFrameDestroyV1 {
    /// Frame to destroy.
    pub frame: i32,
}
