//! Screen overlay functionality for wdisplays.
//!
//! This module provides overlay creation and management for displaying output names.

use crate::protocol::layer_shell::{Layer, ZwlrLayerShellV1};

/// Overlay settings.
#[derive(Debug, Clone, Copy)]
pub struct WdOverlaySettings {
    /// Layer to use.
    pub layer: Layer,
    /// Anchor position.
    pub anchor: (i32, i32),
    /// Margin.
    pub margin: [i32; 4],
    /// Whether to show the overlay.
    pub visible: bool,
}

impl Default for WdOverlaySettings {
    fn default() -> Self {
        Self {
            layer: Layer::Top,
            anchor: (0, 0),
            margin: [0, 0, 0, 0],
            visible: true,
        }
    }
}

/// Output overlay.
pub struct WdOutputOverlay {
    /// Layer surface.
    pub layer_surface: Option<// wayland_client::protocol::zwlr_layer_surface_v1>,
    /// Settings.
    pub settings: WdOverlaySettings,
    /// Output name.
    pub name: String,
    /// Whether the overlay is visible.
    pub visible: bool,
}

impl Default for WdOutputOverlay {
    fn default() -> Self {
        Self {
            layer_surface: None,
            settings: WdOverlaySettings::default(),
            name: String::new(),
            visible: false,
        }
    }
}

impl WdOutputOverlay {
    /// Creates a new output overlay.
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            ..Default::default()
        }
    }

    /// Creates an overlay for the given output.
    pub fn create(
        output: &mut WdOutputOverlay,
        layer_shell: &ZwlrLayerShellV1,
    ) -> Result<(), String> {
        // TODO: Create layer surface
        Ok(())
    }

    /// Destroys the overlay.
    pub fn destroy(&mut self) {
        if let Some(surface) = &mut self.layer_surface {
            // TODO: Destroy surface
        }
        self.layer_surface = None;
    }

    /// Sets the overlay visible.
    pub fn show(&mut self) {
        self.visible = true;
    }

    /// Hides the overlay.
    pub fn hide(&mut self) {
        self.visible = false;
    }

    /// Toggles the overlay visibility.
    pub fn toggle(&mut self) {
        self.visible = !self.visible;
    }

    /// Sets the output name.
    pub fn set_name(&mut self, name: impl Into<String>) {
        self.name = name.into();
    }

    /// Gets the output name.
    pub fn name(&self) -> &str {
        &self.name
    }
}

/// Overlay manager.
pub struct WdOverlayManager {
    /// List of overlays.
    pub overlays: Vec<WdOutputOverlay>,
    /// Layer shell global.
    pub layer_shell: Option<ZwlrLayerShellV1>,
    /// Whether overlays are visible.
    pub show_overlays: bool,
}

impl Default for WdOverlayManager {
    fn default() -> Self {
        Self {
            overlays: Vec::new(),
            layer_shell: None,
            show_overlays: true,
        }
    }
}

impl WdOverlayManager {
    /// Creates a new overlay manager.
    pub fn new() -> Self {
        Self::default()
    }

    /// Creates an overlay for an output.
    pub fn create_overlay(&mut self, output: &mut WdOutputOverlay) -> Result<(), String> {
        if let Some(ref layer_shell) = self.layer_shell {
            WdOutputOverlay::create(output, layer_shell)
        } else {
            Ok(())
        }
    }

    /// Destroys an overlay.
    pub fn destroy_overlay(&mut self, output: &mut WdOutputOverlay) {
        output.destroy();
    }

    /// Shows all overlays.
    pub fn show_all(&mut self) {
        for overlay in &mut self.overlays {
            overlay.show();
        }
        self.show_overlays = true;
    }

    /// Hides all overlays.
    pub fn hide_all(&mut self) {
        for overlay in &mut self.overlays {
            overlay.hide();
        }
        self.show_overlays = false;
    }

    /// Toggles overlay visibility.
    pub fn toggle_all(&mut self) {
        self.show_overlays = !self.show_overlays;
        if self.show_overlays {
            self.show_all();
        } else {
            self.hide_all();
        }
    }

    /// Gets the number of overlays.
    pub fn len(&self) -> usize {
        self.overlays.len()
    }

    /// Checks if there are any overlays.
    pub fn is_empty(&self) -> bool {
        self.overlays.is_empty()
    }
}
