//! Viewport management for wdisplays.
//!
//! This module provides viewport management and rendering calculations.

/// Viewport settings.
#[derive(Debug, Clone, Copy)]
pub struct WdViewportSettings {
    /// Zoom level.
    pub zoom: f64,
    /// Canvas margin.
    pub margin: i32,
    /// Scroll x offset.
    pub scroll_x: i32,
    /// Scroll y offset.
    pub scroll_y: i32,
    /// Viewport width.
    pub viewport_width: i32,
    /// Viewport height.
    pub viewport_height: i32,
    /// Canvas x origin.
    pub x_origin: i32,
    /// Canvas y origin.
    pub y_origin: i32,
}

impl Default for WdViewportSettings {
    fn default() -> Self {
        Self {
            zoom: 0.1,
            margin: 40,
            scroll_x: 0,
            scroll_y: 0,
            viewport_width: 0,
            viewport_height: 0,
            x_origin: 0,
            y_origin: 0,
        }
    }
}

/// Viewport manager.
pub struct WdViewportManager {
    /// Current viewport settings.
    pub settings: WdViewportSettings,
    /// Last update time.
    pub last_update: u64,
}

impl Default for WdViewportManager {
    fn default() -> Self {
        Self {
            settings: WdViewportSettings::default(),
            last_update: 0,
        }
    }
}

impl WdViewportManager {
    /// Creates a new viewport manager.
    pub fn new() -> Self {
        Self::default()
    }

    /// Gets the visible area width.
    pub fn visible_width(&self) -> i32 {
        self.settings.viewport_width
    }

    /// Gets the visible area height.
    pub fn visible_height(&self) -> i32 {
        self.settings.viewport_height
    }

    /// Gets the x origin.
    pub fn x_origin(&self) -> i32 {
        self.settings.x_origin
    }

    /// Gets the y origin.
    pub fn y_origin(&self) -> i32 {
        self.settings.y_origin
    }

    /// Gets the zoom level.
    pub fn zoom(&self) -> f64 {
        self.settings.zoom
    }

    /// Sets the zoom level.
    pub fn set_zoom(&mut self, zoom: f64) {
        self.settings.zoom = zoom.clamp(0.001, 1000.0);
    }

    /// Zooms in by a factor.
    pub fn zoom_in(&mut self, factor: f64) {
        self.settings.zoom = (self.settings.zoom / factor).clamp(0.001, 1000.0);
    }

    /// Zooms out by a factor.
    pub fn zoom_out(&mut self, factor: f64) {
        self.settings.zoom = (self.settings.zoom * factor).clamp(0.001, 1000.0);
    }

    /// Resets zoom to default.
    pub fn reset_zoom(&mut self) {
        self.settings.zoom = 0.1;
    }
}
