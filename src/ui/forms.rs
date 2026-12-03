//! Configuration forms for wdisplays.
//!
//! This module provides GTK forms for configuring output heads.

use gtk::prelude::*;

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

/// Mode selection box for display modes.
pub struct WdModeSelection {
    /// Box containing mode buttons.
    pub mode_box: gtk::Box,
}

impl Default for WdModeSelection {
    fn default() -> Self {
        Self::new()
    }
}
impl WdModeSelection {
    /// Creates a new mode selection.
    pub fn new() -> Self {
        let mode_box = gtk::Box::new(gtk::Orientation::Horizontal, 0);
        Self { mode_box }
    }

    /// Adds a mode button.
    pub fn add_mode(&self, name: &str, _mode: &WdMode) {
        let button = gtk::RadioButton::new();
        button.set_label(name);
        self.mode_box.pack_start(&button, false, false, 0);
    }
}

/// Rotation selection widget.
pub struct WdRotationSelection {
    /// Box containing rotation buttons.
    pub rotation_box: gtk::Box,
}

impl Default for WdRotationSelection {
    fn default() -> Self {
        Self::new()
    }
}
impl WdRotationSelection {
    /// Creates a new rotation selection.
    pub fn new() -> Self {
        let rotation_box = gtk::Box::new(gtk::Orientation::Horizontal, 0);
        Self { rotation_box }
    }

    /// Adds a rotation option.
    pub fn add_rotation(&self, _rotation: u8, label: &str) {
        let radio = gtk::RadioButton::new();
        radio.set_label(label);
        self.rotation_box.pack_start(&radio, false, false, 0);
    }
}
