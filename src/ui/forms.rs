//! Configuration forms for wdisplays.
//!
//! This module provides GTK forms for configuring output heads.

use gtk::prelude::*;
use gtk::Box;
use gtk::Orientation;
use gtk::Template;
use gtk::TemplateChild;

/// Configuration form for an output head.
#[derive(Template)]
#[template(child_type = Widget, resource = "/head.ui")]
pub struct WdHeadForm {
    #[template_child]
    pub enabled: TemplateChild<ToggleButton>,
    #[template_child]
    pub scale: TemplateChild<SpinButton>,
    #[template_child]
    pub pos_x: TemplateChild<SpinButton>,
    #[template_child]
    pub pos_y: TemplateChild<SpinButton>,
    #[template_child]
    pub width: TemplateChild<SpinButton>,
    #[template_child]
    pub height: TemplateChild<SpinButton>,
    #[template_child]
    pub refresh: TemplateChild<SpinButton>,
    #[template_child]
    pub flipped: TemplateChild<ToggleButton>,
    #[template_child]
    pub mode_box: TemplateChild<Box>,
    #[template_child]
    pub rotate_button: TemplateChild<Button>,
    #[template_child]
    pub description: TemplateChild<Label>,
    #[template_child]
    pub physical_size: TemplateChild<Label>,
}

impl WdHeadForm {
    /// Creates a new head form.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets whether the head is enabled.
    pub fn set_enabled(&self, enabled: bool) {
        self.enabled.set_active(enabled);
    }

    /// Sets the scale factor.
    pub fn set_scale(&self, scale: f64) {
        self.scale.set_value(scale);
    }

    /// Sets the X position.
    pub fn set_x(&self, x: i32) {
        self.pos_x.set_value(x as f64);
    }

    /// Sets the Y position.
    pub fn set_y(&self, y: i32) {
        self.pos_y.set_value(y as f64);
    }

    /// Sets the width.
    pub fn set_width(&self, width: i32) {
        self.width.set_value(width as f64);
    }

    /// Sets the height.
    pub fn set_height(&self, height: i32) {
        self.height.set_value(height as f64);
    }

    /// Sets the refresh rate.
    pub fn set_refresh(&self, refresh: i32) {
        self.refresh.set_value(refresh as f64);
    }

    /// Sets whether the output is flipped.
    pub fn set_flipped(&self, flipped: bool) {
        self.flipped.set_active(flipped);
    }

    /// Sets the description.
    pub fn set_description(&self, description: &str) {
        self.description.set_markup(description);
    }

    /// Sets the physical size.
    pub fn set_physical_size(&self, width_mm: i32, height_mm: i32) {
        let size_str = format!("{}mm × {}mm", width_mm, height_mm);
        self.physical_size.set_text(&size_str);
    }
}

/// Mode selection box for display modes.
pub struct WdModeSelection {
    /// Box containing mode buttons.
    pub mode_box: Box,
}

impl WdModeSelection {
    /// Creates a new mode selection.
    pub fn new() -> Self {
        let mode_box = Box::new(Orientation::Horizontal, 0);
        Self { mode_box }
    }

    /// Adds a mode button.
    pub fn add_mode(&self, name: &str, mode: &WdMode) {
        let button = gtk::RadioButton::new(None);
        button.set_label(name);
        self.mode_box.pack_start(&button, false, false, 0);
    }
}

/// Rotation selection widget.
pub struct WdRotationSelection {
    /// Box containing rotation buttons.
    pub rotation_box: Box,
}

impl WdRotationSelection {
    /// Creates a new rotation selection.
    pub fn new() -> Self {
        let rotation_box = Box::new(Orientation::Horizontal, 0);
        Self { rotation_box }
    }

    /// Adds a rotation option.
    pub fn add_rotation(&self, rotation: u8, label: &str) {
        let radio = gtk::RadioButton::new(None);
        radio.set_label(label);
        self.rotation_box.pack_start(&radio, false, false, 0);
    }
}

/// Represents a display mode.
#[derive(Debug, Clone)]
pub struct WdMode {
    /// Width in pixels.
    pub width: i32,
    /// Height in pixels.
    pub height: i32,
    /// Refresh rate in mHz.
    pub refresh: i32,
    /// Whether this is the preferred mode.
    pub preferred: bool,
}

impl WdMode {
    /// Creates a new mode.
    pub fn new(width: i32, height: i32, refresh: i32, preferred: bool) -> Self {
        Self {
            width,
            height,
            refresh,
            preferred,
        }
    }

    /// Formats the mode as a string.
    pub fn format(&self) -> String {
        format!(
            "{}×{}@{:.1}Hz",
            self.width,
            self.height,
            self.refresh as f64 / 1000.0
        )
    }
}
