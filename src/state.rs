//! Core state management for wdisplays.
//!
//! This module defines the main state structures that represent the application's
//! configuration and runtime state.

use std::{
    collections::{HashMap, HashSet},
    sync::{Arc, Mutex},
};

use wayland_client::protocol::wl_list;

/// Maximum number of outputs we track.
const HEADS_MAX: usize = 64;

/// Duration for hover effects in microseconds.
const HOVER_USECS: u64 = 100_000;

/// Represents an output (monitor) in the virtual layout.
pub struct WdOutput {
    /// Name of the output.
    pub name: String,
    /// Wayland output resource.
    pub wl_output: Option<wayland_client::protocol::wl_output>,
    /// XDG output for name lookup.
    pub xdg_output: Option<wayland_client::protocol::zxdg_output_v1>,
    /// List of frames captured for this output.
    pub frames: Vec<WdFrame>,
    /// Overlay window for displaying output name.
    pub overlay_window: Option<gtk::prelude::GtkWindow>,
    /// Layer surface for the overlay.
    pub overlay_surface: Option<wayland_client::protocol::zwlr_layer_surface_v1>,
}

impl WdOutput {
    /// Creates a new output.
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            wl_output: None,
            xdg_output: None,
            frames: Vec::new(),
            overlay_window: None,
            overlay_surface: None,
        }
    }
}

/// Represents a captured frame from an output.
pub struct WdFrame {
    /// Wayland frame resource.
    pub wlr_frame: Option<wayland_client::protocol::zwlr_screencopy_frame_v1>,
    /// File descriptor for the frame data.
    pub capture_fd: Option<RawFd>,
    /// Stride (bytes per row).
    pub stride: usize,
    /// Width in pixels.
    pub width: usize,
    /// Height in pixels.
    pub height: usize,
    /// Shared memory pool for the buffer.
    pub pool: Option<wayland_client::protocol::wl_shm_pool>,
    /// Wayland buffer for the frame.
    pub buffer: Option<wayland_client::protocol::wl_buffer>,
    /// Raw pixel data.
    pub pixels: Option<Vec<u8>>,
    /// Timestamp of the frame.
    pub tick: u64,
    /// Whether Y coordinates are inverted.
    pub y_invert: bool,
    /// Whether RGB needs swapping.
    pub swap_rgb: bool,
}

use std::os::unix::io::RawFd;

/// Configuration for an output head (individual display area).
#[derive(Clone, Debug)]
pub struct WdHeadConfig {
    /// Whether this head is enabled.
    pub enabled: bool,
    /// Output width.
    pub width: i32,
    /// Output height.
    pub height: i32,
    /// Refresh rate in mHz.
    pub refresh: i32,
    /// X position.
    pub x: i32,
    /// Y position.
    pub y: i32,
    /// Scale factor.
    pub scale: f64,
    /// Transform.
    pub transform: WlOutputTransform,
}

/// Transform enumeration.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WlOutputTransform {
    Normal = 0,
    Flipped = 1,
    Rotate90 = 2,
    FlippedRotate90 = 3,
    Rotate180 = 4,
    FlippedRotate180 = 5,
    Rotate270 = 6,
    FlippedRotate270 = 7,
}

/// Mode for an output head.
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
    /// Wayland mode resource.
    pub wlr_mode: Option<wayland_client::protocol::zwlr_output_mode_v1>,
}

/// Custom mode for an output head (when no predefined mode is selected).
#[derive(Debug, Clone, Copy)]
pub struct WdCustomMode {
    /// Width in pixels.
    pub width: i32,
    /// Height in pixels.
    pub height: i32,
    /// Refresh rate in mHz.
    pub refresh: i32,
}

impl Default for WdCustomMode {
    fn default() -> Self {
        Self {
            width: 0,
            height: 0,
            refresh: 0,
        }
    }
}

/// Main rendering data for an output head.
#[derive(Debug, Default)]
pub struct WdRenderHeadData {
    /// When this data was last updated (microseconds since epoch).
    pub updated_at: u64,
    /// When hover effect started.
    pub hover_begin: u64,
    /// When click effect started.
    pub click_begin: u64,
    /// Top-left corner x.
    pub x1: f32,
    /// Top-left corner y.
    pub y1: f32,
    /// Bottom-right corner x.
    pub x2: f32,
    /// Bottom-right corner y.
    pub y2: f32,
    /// Queued rotation flag.
    pub queued: WdRenderHeadFlags,
    /// Active rotation flag.
    pub active: WdRenderHeadFlags,
    /// Raw pixel data.
    pub pixels: Option<Vec<u8>>,
    /// Texture stride.
    pub tex_stride: usize,
    /// Texture width.
    pub tex_width: usize,
    /// Texture height.
    pub tex_height: usize,
    /// Whether this is a preview.
    pub preview: bool,
    /// Whether Y is inverted.
    pub y_invert: bool,
    /// Whether RGB needs swapping.
    pub swap_rgb: bool,
    /// Whether mouse is hovering over this head.
    pub hovered: bool,
    /// Whether this head is clicked.
    pub clicked: bool,
}

/// Flags for rendering head data.
#[derive(Debug, Default, Clone, Copy)]
pub struct WdRenderHeadFlags {
    /// Rotation flag (bit 0).
    pub rotation: u8,
    /// X inversion flag.
    pub x_invert: bool,
}

impl WdRenderHeadFlags {
    /// Creates a flags with rotation applied.
    pub fn with_rotation(rotation: u8) -> Self {
        Self {
            rotation,
            x_invert: false,
        }
    }
}

/// Global rendering state.
#[derive(Debug, Default)]
pub struct WdRenderData {
    /// Foreground color (RGBA).
    pub fg_color: [f32; 4],
    /// Background color (RGBA).
    pub bg_color: [f32; 4],
    /// Border color (RGBA).
    pub border_color: [f32; 4],
    /// Selection color (RGBA).
    pub selection_color: [f32; 4],
    /// Viewport width.
    pub viewport_width: usize,
    /// Viewport height.
    pub viewport_height: usize,
    /// Total rendered width.
    pub width: i32,
    /// Total rendered height.
    pub height: i32,
    /// Scroll x offset.
    pub scroll_x: i32,
    /// Scroll y offset.
    pub scroll_y: i32,
    /// X origin of the canvas.
    pub x_origin: i32,
    /// Y origin of the canvas.
    pub y_origin: i32,
    /// Last update timestamp.
    pub updated_at: u64,
    /// List of heads to render.
    pub heads: Vec<WdRenderHeadData>,
}

/// Point with x and y coordinates.
#[derive(Debug, Clone, Copy)]
pub struct WdPoint {
    /// X coordinate.
    pub x: f64,
    /// Y coordinate.
    pub y: f64,
}

/// Main application state.
pub struct WdState {
    /// XDG output manager for getting output names.
    pub xdg_output_manager: Option<wayland_client::protocol::zxdg_output_manager_v1>,
    /// Output manager for virtual layout.
    pub output_manager: Option<wayland_client::protocol::zwlr_output_manager_v1>,
    /// Screencopy manager for frame capture.
    pub copy_manager: Option<wayland_client::protocol::zwlr_screencopy_manager_v1>,
    /// Layer shell for overlays.
    pub layer_shell: Option<wayland_client::protocol::zwlr_layer_shell_v1>,
    /// Shared memory for frame buffers.
    pub shm: Option<wayland_client::protocol::wl_shm>,
    /// List of output heads.
    pub heads: Vec<WdHead>,
    /// List of outputs.
    pub outputs: Vec<WdOutput>,
    /// Wayland serial for new resources.
    pub serial: u32,
    /// Whether apply is pending.
    pub apply_pending: bool,
    /// Whether to auto-apply changes.
    pub autoapply: bool,
    /// Whether capture is active.
    pub capture: bool,
    /// Whether to show overlay names.
    pub show_overlay: bool,
    /// Zoom level.
    pub zoom: f64,
    /// Currently clicked head.
    pub clicked: Option<WdRenderHeadData>,
    /// Drag offset for click.
    pub click_offset: WdPoint,
    /// Whether panning is active.
    pub panning: bool,
    /// Last pan position.
    pub pan_last: WdPoint,
    /// GTK header stack.
    pub header_stack: gtk::prelude::GtkStack,
    /// GTK stack for output forms.
    pub stack: gtk::prelude::GtkBox,
    /// Scrolled window for the canvas.
    pub scroller: gtk::prelude::GtkScrolledWindow,
    /// GL canvas for rendering.
    pub canvas: gtk::prelude::GtkGLArea,
    /// Spinner for apply state.
    pub spinner: gtk::prelude::GtkSpinner,
    /// Zoom out button.
    pub zoom_out: gtk::prelude::GtkButton,
    /// Zoom reset button.
    pub zoom_reset: gtk::prelude::GtkButton,
    /// Zoom in button.
    pub zoom_in: gtk::prelude::GtkButton,
    /// Overlay widget.
    pub overlay: gtk::prelude::GtkOverlay,
    /// Info bar.
    pub info_bar: gtk::prelude::GtkInfoBar,
    /// Info label.
    pub info_label: gtk::prelude::GtkLabel,
    /// Menu button.
    pub menu_button: gtk::prelude::GtkButton,
    /// Grab cursor.
    pub grab_cursor: Option<gtk::prelude::GdkCursor>,
    /// Grabbing cursor.
    pub grabbing_cursor: Option<gtk::prelude::GdkCursor>,
    /// Move cursor.
    pub move_cursor: Option<gtk::prelude::GdkCursor>,
    /// Canvas tick callback.
    pub canvas_tick: u32,
    /// GL data for rendering.
    pub gl_data: Option<WdGlData>,
    /// Rendering data.
    pub render: WdRenderData,
}

/// OpenGL rendering data.
pub struct WdGlData {
    /// Compiled shaders.
    pub shaders: Vec<glutin::Shader>,
    /// Program.
    pub program: Option<glutin::Program>,
    /// Texture for each head.
    pub textures: Vec<Option<glutin::Texture>>,
}

/// Head (individual display area with metadata).
pub struct WdHead {
    /// Parent state.
    pub state: Option<Arc<Mutex<WdState>>>,
    /// Wayland head resource.
    pub wlr_head: Option<wayland_client::protocol::zwlr_output_head_v1>,
    /// Parent output.
    pub output: Option<WdOutput>,
    /// Rendering data.
    pub render: Option<WdRenderHeadData>,
    /// Surface for text rendering.
    pub surface: Option<cairo::Surface>,
    /// Unique ID.
    pub id: u32,
    /// Name.
    pub name: String,
    /// Description.
    pub description: Option<String>,
    /// Physical width in mm.
    pub physical_width: i32,
    /// Physical height in mm.
    pub physical_height: i32,
    /// List of modes.
    pub modes: Vec<WdMode>,
    /// Whether enabled.
    pub enabled: bool,
    /// Selected mode.
    pub mode: Option<WdMode>,
    /// Custom mode.
    pub custom_mode: WdCustomMode,
    /// X position.
    pub x: i32,
    /// Y position.
    pub y: i32,
    /// Transform.
    pub transform: WlOutputTransform,
    /// Scale factor.
    pub scale: f64,
}

impl Default for WdHead {
    fn default() -> Self {
        Self {
            state: None,
            wlr_head: None,
            output: None,
            render: None,
            surface: None,
            id: 0,
            name: String::new(),
            description: None,
            physical_width: 0,
            physical_height: 0,
            modes: Vec::new(),
            enabled: false,
            mode: None,
            custom_mode: WdCustomMode::default(),
            x: 0,
            y: 0,
            transform: WlOutputTransform::Normal,
            scale: 1.0,
        }
    }
}

/// Constants from the original C code.
pub mod constants {
    pub const HEADS_MAX: usize = 64;
    pub const HOVER_USECS: u64 = 100_000;
    pub const DEFAULT_ZOOM: f64 = 0.1;
    pub const MIN_ZOOM: f64 = 1.0 / 1000.0;
    pub const MAX_ZOOM: f64 = 1000.0;
    pub const CANVAS_MARGIN: i32 = 40;
}

impl WdState {
    /// Creates a new application state.
    pub fn new() -> Self {
        Self {
            xdg_output_manager: None,
            output_manager: None,
            copy_manager: None,
            layer_shell: None,
            shm: None,
            heads: Vec::new(),
            outputs: Vec::new(),
            serial: 0,
            apply_pending: false,
            autoapply: false,
            capture: false,
            show_overlay: false,
            zoom: constants::DEFAULT_ZOOM,
            clicked: None,
            click_offset: WdPoint { x: 0.0, y: 0.0 },
            panning: false,
            pan_last: WdPoint { x: 0.0, y: 0.0 },
            header_stack: gtk::prelude::GtkStack::new(),
            stack: gtk::prelude::GtkBox::new(),
            scroller: gtk::prelude::GtkScrolledWindow::new(),
            canvas: gtk::prelude::GtkGLArea::new(),
            spinner: gtk::prelude::GtkSpinner::new(),
            zoom_out: gtk::prelude::GtkButton::new(),
            zoom_reset: gtk::prelude::GtkButton::new(),
            zoom_in: gtk::prelude::GtkButton::new(),
            overlay: gtk::prelude::GtkOverlay::new(),
            info_bar: gtk::prelude::GtkInfoBar::new(),
            info_label: gtk::prelude::GtkLabel::new(),
            menu_button: gtk::prelude::GtkButton::new(),
            grab_cursor: None,
            grabbing_cursor: None,
            move_cursor: None,
            canvas_tick: 0,
            gl_data: None,
            render: WdRenderData::default(),
        }
    }
}

impl WdHead {
    /// Creates a new head.
    pub fn new(state: Option<Arc<Mutex<WdState>>>) -> Self {
        Self {
            state,
            ..Default::default()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_transform_conversion() {
        let transform = WlOutputTransform::Rotate90;
        assert_eq!(transform.to_c(), 2);
        assert_eq!(WlOutputTransform::from_c(2), Some(transform));
    }

    #[test]
    fn test_custom_mode_default() {
        let mode = WdCustomMode::default();
        assert_eq!(mode.width, 0);
        assert_eq!(mode.height, 0);
        assert_eq!(mode.refresh, 0);
    }

    #[test]
    fn test_render_flags() {
        let flags = WdRenderHeadFlags::with_rotation(1);
        assert_eq!(flags.rotation, 1);
        assert!(!flags.x_invert);
    }
}
