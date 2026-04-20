//! Custom GTK widgets for wdisplays.
//!
//! This module provides custom widgets used in the application.

use gtk::prelude::*;
use gtk::{GLArea, ScrolledWindow};

/// Custom widget for displaying an output head in the viewport.
#[derive(Default)]
pub struct WdHeadWidget {
    /// Label for output name.
    pub label: Option<gtk::Label>,
    /// Frame container.
    pub frame: Option<gtk::Frame>,
    /// Button widget.
    pub button: Option<gtk::Button>,
}

impl WdHeadWidget {
    /// Creates a new head widget.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the output name.
    pub fn set_name(&mut self, name: &str) {
        if let Some(label) = &mut self.label {
            label.set_label(name);
        }
    }

    /// Sets whether the head is enabled.
    pub fn set_enabled(&mut self, enabled: bool) {
        if let Some(frame) = &mut self.frame {
            frame.set_visible(enabled);
        }
    }

    /// Sets the mouse cursor.
    pub fn set_cursor(&mut self, _cursor: &str) {
        // Placeholder - cursor support not implemented
    }
}

/// Custom widget for the canvas viewport.
#[derive(Default)]
pub struct WdViewportWidget {
    /// GL canvas for rendering.
    pub canvas: Option<GLArea>,
    /// Scrolled window container.
    pub scroller: Option<ScrolledWindow>,
}

impl WdViewportWidget {
    /// Creates a new viewport widget.
    pub fn new() -> Self {
        Self::default()
    }
}

/// Custom widget for zoom controls.
#[derive(Default)]
pub struct WdZoomWidget {
    /// Zoom out button.
    pub zoom_out: Option<gtk::Button>,
    /// Zoom reset button.
    pub zoom_reset: Option<gtk::Button>,
    /// Zoom in button.
    pub zoom_in: Option<gtk::Button>,
}

impl WdZoomWidget {
    /// Creates a new zoom widget.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the zoom level.
    pub fn set_zoom(&mut self, _zoom: f64) {
        // Update zoom display
    }
}
