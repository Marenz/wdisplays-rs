//! Scene graph for wdisplays.
//!
//! This module provides the scene graph representation for rendering.

use std::f32::consts::PI;

use crate::state::{constants, WdRenderData, WdRenderHeadData};

/// Represents a visual element in the scene.
#[derive(Debug, Clone)]
pub enum WdSceneElement {
    /// A rectangle (output head).
    Rectangle(WdRectangle),
    /// Text label.
    Text(WdTextLabel),
    /// Image/texture.
    Image(WdTextureElement),
}

/// Rectangle element.
#[derive(Debug, Clone)]
pub struct WdRectangle {
    /// Top-left corner.
    pub x: f32,
    /// Top-left corner y.
    pub y: f32,
    /// Width.
    pub width: f32,
    /// Height.
    pub height: f32,
    /// Color (RGBA).
    pub color: [f32; 4],
    /// Whether it's selected.
    pub selected: bool,
    /// Whether it's hovered.
    pub hovered: bool,
    /// Rotation angle in degrees.
    pub rotation: f32,
}

impl Default for WdRectangle {
    fn default() -> Self {
        Self {
            x: 0.0,
            y: 0.0,
            width: 100.0,
            height: 100.0,
            color: [0.0, 0.0, 0.0, 1.0],
            selected: false,
            hovered: false,
            rotation: 0.0,
        }
    }
}

/// Text label element.
#[derive(Debug, Clone)]
pub struct WdTextLabel {
    /// Text content.
    pub text: String,
    /// Font size.
    pub font_size: f32,
    /// Font color (RGBA).
    pub color: [f32; 4],
    /// Position.
    pub x: f32,
    /// Position y.
    pub y: f32,
    /// Alignment.
    pub alignment: WdTextAlignment,
}

/// Text alignment.
#[derive(Debug, Clone, Copy)]
pub enum WdTextAlignment {
    /// Top-left.
    TopLeft,
    /// Top-center.
    TopCenter,
    /// Top-right.
    TopRight,
    /// Center.
    Center,
    /// Bottom-left.
    BottomLeft,
    /// Bottom-center.
    BottomCenter,
    /// Bottom-right.
    BottomRight,
}

/// Texture element.
#[derive(Debug, Clone)]
pub struct WdTextureElement {
    /// Texture ID.
    pub texture_id: usize,
    /// Source rectangle x.
    pub src_x: f32,
    /// Source rectangle y.
    pub src_y: f32,
    /// Source width.
    pub src_width: f32,
    /// Source height.
    pub src_height: f32,
    /// Destination rectangle x.
    pub dst_x: f32,
    /// Destination rectangle y.
    pub dst_y: f32,
    /// Destination width.
    pub dst_width: f32,
    /// Destination height.
    pub dst_height: f32,
}

/// Scene representing the entire viewport.
pub struct WdScene {
    /// List of elements.
    pub elements: Vec<WdSceneElement>,
    /// Background color.
    pub background: [f32; 4],
    /// Foreground color.
    pub foreground: [f32; 4],
    /// Border color.
    pub border: [f32; 4],
    /// Selection color.
    pub selection: [f32; 4],
    /// Canvas dimensions.
    pub canvas_width: i32,
    /// Canvas height.
    pub canvas_height: i32,
    /// Scroll x offset.
    pub scroll_x: i32,
    /// Scroll y offset.
    pub scroll_y: i32,
    /// X origin.
    pub x_origin: i32,
    /// Y origin.
    pub y_origin: i32,
}

impl Default for WdScene {
    fn default() -> Self {
        Self {
            elements: Vec::new(),
            background: [0.0, 0.0, 0.0, 1.0],
            foreground: [1.0, 1.0, 1.0, 1.0],
            border: [0.5, 0.5, 0.5, 1.0],
            selection: [0.2, 0.3, 0.5, 1.0],
            canvas_width: 800,
            canvas_height: 600,
            scroll_x: 0,
            scroll_y: 0,
            x_origin: 0,
            y_origin: 0,
        }
    }
}

impl WdScene {
    /// Creates a new scene.
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds a rectangle element.
    pub fn add_rectangle(&mut self, rect: WdRectangle) {
        self.elements.push(WdSceneElement::Rectangle(rect));
    }

    /// Adds a text label.
    pub fn add_text(&mut self, label: WdTextLabel) {
        self.elements.push(WdSceneElement::Text(label));
    }

    /// Adds a texture element.
    pub fn add_image(&mut self, image: WdTextureElement) {
        self.elements.push(WdSceneElement::Image(image));
    }

    /// Clears all elements.
    pub fn clear(&mut self) {
        self.elements.clear();
    }

    /// Gets the number of elements.
    pub fn len(&self) -> usize {
        self.elements.len()
    }

    /// Checks if the scene is empty.
    pub fn is_empty(&self) -> bool {
        self.elements.is_empty()
    }
}

/// Converts a WdRenderHeadData to a WdRectangle.
pub fn render_head_to_rectangle(render: &WdRenderHeadData, zoom: f64, margin: i32) -> WdRectangle {
    WdRectangle {
        x: render.x1 as f32,
        y: render.y1 as f32,
        width: (render.x2 - render.x1) as f32,
        height: (render.y2 - render.y1) as f32,
        color: crate::state::constants::BORDER_COLOR,
        selected: render.clicked,
        hovered: render.hovered,
        rotation: 0.0,
    }
}
