//! Viewport management for wdisplays.
//!
//! This module provides viewport management and rendering calculations.

use crate::state::{WdRenderData, WdRenderHeadData};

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

    /// Updates viewport settings from render data.
    pub fn update(&mut self, render: &WdRenderData) {
        self.settings.viewport_width = render.viewport_width as i32;
        self.settings.viewport_height = render.viewport_height as i32;
        self.settings.scroll_x = render.scroll_x;
        self.settings.scroll_y = render.scroll_y;
        self.settings.x_origin = render.x_origin;
        self.settings.y_origin = render.y_origin;
        self.last_update = render.updated_at;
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

    /// Calculates the transformed position.
    pub fn transform_position(&self, x: i32, y: i32) -> (f32, f32) {
        (
            (x - self.settings.scroll_x - self.settings.x_origin) as f32
                * self.settings.zoom as f32,
            (y - self.settings.scroll_y - self.settings.y_origin) as f32
                * self.settings.zoom as f32,
        )
    }

    /// Calculates the inverse transformed position.
    pub fn inverse_transform(&self, x: f32, y: f32) -> (i32, i32) {
        (
            (x / self.settings.zoom as f32
                + self.settings.scroll_x as f32
                + self.settings.x_origin as f32) as i32,
            (y / self.settings.zoom as f32
                + self.settings.scroll_y as f32
                + self.settings.y_origin as f32) as i32,
        )
    }

    /// Updates from render data.
    pub fn update_from_render(&mut self, render: &WdRenderData) {
        self.settings.viewport_width = render.viewport_width;
        self.settings.viewport_height = render.viewport_height;
        self.settings.scroll_x = render.scroll_x;
        self.settings.scroll_y = render.scroll_y;
        self.settings.x_origin = render.x_origin;
        self.settings.y_origin = render.y_origin;
        self.last_update = render.updated_at;
    }
}

/// Manages head rendering data.
pub struct WdHeadRenderManager {
    /// List of head render data.
    pub heads: Vec<WdRenderHeadData>,
    /// Clicked head.
    pub clicked: Option<WdRenderHeadData>,
    /// Panning state.
    pub panning: bool,
    /// Click offset.
    pub click_offset: (f64, f64),
    /// Last pan position.
    pub pan_last: (f64, f64),
}

impl Default for WdHeadRenderManager {
    fn default() -> Self {
        Self {
            heads: Vec::new(),
            clicked: None,
            panning: false,
            click_offset: (0.0, 0.0),
            pan_last: (0.0, 0.0),
        }
    }
}

impl WdHeadRenderManager {
    /// Creates a new head render manager.
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds a head render data.
    pub fn add_head(&mut self, render: WdRenderHeadData) {
        self.heads.push(render);
    }

    /// Sets the clicked head.
    pub fn set_clicked(&mut self, clicked: Option<WdRenderHeadData>) {
        self.clicked = clicked;
    }

    /// Sets panning state.
    pub fn set_panning(&mut self, panning: bool) {
        self.panning = panning;
    }

    /// Sets the click offset.
    pub fn set_click_offset(&mut self, offset: (f64, f64)) {
        self.click_offset = offset;
    }

    /// Sets the last pan position.
    pub fn set_pan_last(&mut self, position: (f64, f64)) {
        self.pan_last = position;
    }

    /// Checks if a point is within a head.
    pub fn contains_point(&self, x: f64, y: f64) -> Option<&WdRenderHeadData> {
        for render in &self.heads {
            if x >= render.x1 && x < render.x2 && y >= render.y1 && y < render.y2 {
                return Some(render);
            }
        }
        None
    }

    /// Gets the head at the given position.
    pub fn get_head_at(&self, x: f64, y: f64) -> Option<&WdRenderHeadData> {
        self.contains_point(x, y)
    }
}
