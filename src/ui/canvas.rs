//! GL canvas rendering for wdisplays.
//!
//! This module provides OpenGL rendering for the viewport.

/// GL rendering context for the canvas.
pub struct WdGlCanvas {
    /// OpenGL context.
    pub context: *mut std::ffi::c_void,
    /// Texture for each head.
    pub textures: Vec<u32>,
}

impl Default for WdGlCanvas {
    fn default() -> Self {
        Self::new()
    }
}
impl WdGlCanvas {
    /// Creates a new GL canvas.
    pub fn new() -> Self {
        Self {
            context: std::ptr::null_mut(),
            textures: Vec::new(),
        }
    }

    /// Renders the scene.
    pub fn render(&mut self) {
        // TODO: Implement actual rendering
    }
}

impl Drop for WdGlCanvas {
    fn drop(&mut self) {
        // TODO: Cleanup textures
    }
}
