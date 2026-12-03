//! Core state management for wdisplays.
//!
//! This module defines the main state structures that represent the application's
//! configuration and runtime state.

use std::fmt;
use std::os::fd::RawFd;

/// Maximum number of outputs we track.
const HEADS_MAX: usize = 64;

/// Duration for hover effects in microseconds.
const HOVER_USECS: u64 = 100_000;

/// Represents an output (monitor) in the virtual layout.
#[derive(Debug, Clone)]
pub struct WdOutput {
    /// Name of the output.
    pub name: String,
    /// List of frames captured for this output.
    pub frames: Vec<WdFrame>,
    /// Overlay window for displaying output name.
    pub overlay_window: Option<gtk::Window>,
}

impl WdOutput {
    /// Creates a new output.
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            frames: Vec::new(),
            overlay_window: None,
        }
    }
}

/// Represents a captured frame from an output.
pub struct WdFrame {
    /// Wayland frame resource.
    // pub wlr_frame: Option<// wayland_client::protocol::screencopy::zwlr_screencopy_frame_v1>,
    /// File descriptor for the frame data.
    pub capture_fd: Option<RawFd>,
    /// Stride (bytes per row).
    pub stride: usize,
    /// Width in pixels.
    pub width: usize,
    /// Height in pixels.
    pub height: usize,
    /// Shared memory pool for the buffer.
    // pub pool: Option<wayland_client::protocol::shm::wl_shm_pool>,
    /// Wayland buffer for the frame.
    // pub buffer: Option<wayland_client::protocol::shm::wl_buffer>,
    /// Raw pixel data.
    pub pixels: Option<Vec<u8>>,
    /// Timestamp of the frame.
    pub tick: u64,
    /// Whether Y coordinates are inverted.
    pub y_invert: bool,
    /// Whether RGB needs swapping.
    pub swap_rgb: bool,
}

impl Clone for WdFrame {
    fn clone(&self) -> Self {
        Self {
            capture_fd: None,
            stride: self.stride,
            width: self.width,
            height: self.height,
            pixels: self.pixels.clone(),
            tick: self.tick,
            y_invert: self.y_invert,
            swap_rgb: self.swap_rgb,
        }
    }
}

impl fmt::Debug for WdFrame {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("WdFrame")
            .field("capture_fd", &self.capture_fd)
            .field("stride", &self.stride)
            .field("width", &self.width)
            .field("height", &self.height)
            .field("pixels", &self.pixels.is_some())
            .field("tick", &self.tick)
            .field("y_invert", &self.y_invert)
            .field("swap_rgb", &self.swap_rgb)
            .finish()
    }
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

impl WlOutputTransform {
    /// Converts the transform to a C enum value.
    pub fn to_c(&self) -> i32 {
        *self as i32
    }

    /// Creates a transform from a C enum value.
    pub fn from_c(value: i32) -> Option<Self> {
        match value {
            0 => Some(Self::Normal),
            1 => Some(Self::Flipped),
            2 => Some(Self::Rotate90),
            3 => Some(Self::FlippedRotate90),
            4 => Some(Self::Rotate180),
            5 => Some(Self::FlippedRotate180),
            6 => Some(Self::Rotate270),
            7 => Some(Self::FlippedRotate270),
            _ => None,
        }
    }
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
#[derive(Debug, Default, Clone)]
pub struct WdRenderHeadData {
    pub head_index: usize,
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
#[derive(Debug, Default, Clone)]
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

#[derive(Clone, Copy)]
pub enum OutputBackend {
    ReadOnly,
    Demo,
    Wayland,
}

/// Main application state.
pub struct WdState {
    pub output_backend: OutputBackend,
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
    pub auto_fit: bool,
    pub adjusting_global: bool,
    pub all_scale_input: Option<gtk::SpinButton>,
    pub rollback: Option<Vec<WdHead>>,
    pub countdown: Option<gtk::Label>,
    pub trial_buttons: Option<(gtk::Label, gtk::Button)>,
    pub editor: Option<gtk::Paned>,
    pub trial_id: u64,
    /// Layout coordinate at the center of the preview, independent of zoom.
    pub view_center: WdPoint,
    /// Currently clicked head.
    pub clicked: Option<WdRenderHeadData>,
    /// Drag offset for click.
    pub click_offset: WdPoint,
    /// Whether panning is active.
    pub panning: bool,
    /// Dragging a head for reposition (render_idx, world_offset).
    pub dragging: Option<(usize, WdPoint)>,
    /// Last pan position.
    pub pan_last: WdPoint,
    /// GTK header stack.
    pub header_stack: Option<gtk::Stack>,
    /// GTK stack for output forms.
    pub stack: Option<gtk::Stack>,
    /// Scrolled window for the canvas.
    pub scroller: Option<gtk::ScrolledWindow>,
    /// Canvas drawing area for rendering output previews.
    pub canvas: Option<gtk::DrawingArea>,
    /// Spinner for apply state.
    pub spinner: Option<gtk::Spinner>,
    /// Zoom out button.
    pub zoom_out: Option<gtk::Button>,
    /// Zoom reset button.
    pub zoom_label: Option<gtk::Label>,
    /// Zoom in button.
    pub zoom_in: Option<gtk::Button>,
    /// Overlay widget.
    pub overlay: Option<gtk::Overlay>,
    /// Info bar.
    pub info_bar: Option<gtk::InfoBar>,
    /// Info label.
    pub info_label: Option<gtk::Label>,
    /// Menu button.
    pub menu_button: Option<gtk::MenuButton>,
    /// Head form widgets (one per head in self.heads).
    pub head_forms: Option<Vec<crate::ui::head_form::HeadForm>>,
    /// Grab cursor.
    pub grab_cursor: Option<String>,
    /// Grabbing cursor.
    pub grabbing_cursor: Option<String>,
    /// Move cursor.
    pub move_cursor: Option<String>,
    /// Canvas tick callback.
    pub canvas_tick: u32,
    /// GL data for rendering.
    pub gl_data: Option<WdGlData>,
    /// Rendering data.
    pub render: WdRenderData,
}

/// OpenGL rendering data.
#[derive(Debug, Default, Clone)]
pub struct WdGlData {
    // pub shaders: Vec<glutin::Shader>,
    // pub program: Option<glutin::Program>,
    // pub textures: Vec<Option<glutin::Texture>>,
}

/// Head (individual display area with metadata).
#[derive(Debug, Clone)]
pub struct WdHead {
    /// Parent output.
    pub output: Option<WdOutput>,
    /// Rendering data.
    pub render: Option<WdRenderHeadData>,
    /// Surface for text rendering.
    pub surface: Option<()>,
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
    ///
    /// GTK widgets must be initialized separately via `init_gtk_widgets`
    /// after `gtk::init()` has been called.
    pub fn new() -> Self {
        Self {
            heads: Vec::new(),
            outputs: Vec::new(),
            serial: 0,
            output_backend: OutputBackend::ReadOnly,
            apply_pending: false,
            autoapply: false,
            capture: false,
            show_overlay: false,
            zoom: constants::DEFAULT_ZOOM,
            auto_fit: true,
            adjusting_global: false,
            all_scale_input: None,
            rollback: None,
            countdown: None,
            trial_buttons: None,
            editor: None,
            trial_id: 0,
            view_center: WdPoint { x: 0., y: 0. },
            clicked: None,
            click_offset: WdPoint { x: 0.0, y: 0.0 },
            panning: false,
            dragging: None,
            pan_last: WdPoint { x: 0.0, y: 0.0 },
            header_stack: None,
            stack: None,
            scroller: None,
            canvas: None,
            spinner: None,
            zoom_out: None,
            zoom_label: None,
            zoom_in: None,
            overlay: None,
            info_bar: None,
            info_label: None,
            menu_button: None,
            head_forms: None,
            grab_cursor: None,
            grabbing_cursor: None,
            move_cursor: None,
            canvas_tick: 0,
            gl_data: None,
            render: WdRenderData::default(),
        }
    }

    /// Initializes GTK widgets that require GTK to be running.
    ///
    /// Call this after `gtk::init()` or after creating a `gtk::Application`.
    pub fn init_gtk_widgets(&mut self) {
        self.header_stack = Some(gtk::Stack::new());
        self.stack = Some(gtk::Stack::new());
        self.scroller = Some(gtk::ScrolledWindow::new(
            None::<&gtk::Adjustment>,
            None::<&gtk::Adjustment>,
        ));
        self.canvas = Some(gtk::DrawingArea::new());
        self.spinner = Some(gtk::Spinner::new());
        self.zoom_out = Some(gtk::Button::with_label("Zoom Out"));
        self.zoom_in = Some(gtk::Button::with_label("Zoom In"));
        self.overlay = Some(gtk::Overlay::new());
        self.info_bar = Some(gtk::InfoBar::new());
        self.info_label = Some(gtk::Label::new(Some("Info")));
        self.menu_button = Some(gtk::MenuButton::new());
    }
}

impl WdHead {
    /// Creates a new head.
    pub fn new() -> Self {
        Self::default()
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
