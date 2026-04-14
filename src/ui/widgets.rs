//! Custom GTK widgets for wdisplays.
//!
//! This module provides custom widgets used in the application.

use gtk::prelude::*;
use gtk::CompositeTemplate;
use gtk::Widget;

/// Custom widget for displaying an output head in the viewport.
#[derive(CompositeTemplate, Default)]
#[template(child_type = Widget, ui = "head.ui")]
pub struct WdHeadWidget {
    #[template_child]
    pub label: template_ref!(Label),
    #[template_child]
    pub frame: template_ref!(Frame),
    #[template_child]
    pub button: template_ref!(Button),
}

impl WdHeadWidget {
    /// Creates a new head widget.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the output name.
    pub fn set_name(&self, name: &str) {
        self.label.as_ref().unwrap().set_label(Some(name));
    }

    /// Sets whether the head is enabled.
    pub fn set_enabled(&self, enabled: bool) {
        self.frame.as_ref().unwrap().set_visible(enabled);
    }

    /// Sets the mouse cursor.
    pub fn set_cursor(&self, cursor: &gtk::Cursor) {
        self.button.set_cursor(Some(cursor));
    }
}

impl Widget for WdHeadWidget {
    fn widget_size_request(&self, layout: &gtk::Requisition, base_size: &gtk::Requisition) {
        // Default implementation
    }
}

/// Custom widget for the canvas viewport.
#[derive(CompositeTemplate, Default)]
#[template(child_type = Widget, ui = "viewport.ui")]
pub struct WdViewportWidget {
    #[template_child]
    pub canvas: template_ref!(GLArea),
    #[template_child]
    pub scroller: template_ref!(ScrolledWindow),
}

impl WdViewportWidget {
    /// Creates a new viewport widget.
    pub fn new() -> Self {
        Self::default()
    }
}

impl Widget for WdViewportWidget {
    fn widget_size_request(&self, layout: &gtk::Requisition, base_size: &gtk::Requisition) {
        // Default implementation
    }
}

/// Custom widget for zoom controls.
#[derive(CompositeTemplate, Default)]
#[template(child_type = Widget)]
pub struct WdZoomWidget {
    #[template_child]
    pub zoom_out: template_ref!(Button),
    #[template_child]
    pub zoom_reset: template_ref!(Button),
    #[template_child]
    pub zoom_in: template_ref!(Button),
}

impl WdZoomWidget {
    /// Creates a new zoom widget.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the zoom level.
    pub fn set_zoom(&self, zoom: f64) {
        // Update zoom display
    }
}

impl Widget for WdZoomWidget {
    fn widget_size_request(&self, layout: &gtk::Requisition, base_size: &gtk::Requisition) {
        // Default implementation
    }
}
