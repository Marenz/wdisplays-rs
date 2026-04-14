//! GL canvas rendering for wdisplays.
//!
//! This module provides OpenGL rendering for the viewport.

use gtk::prelude::*;
use gtk::GLArea;

/// GL rendering context for the canvas.
pub struct WdGlCanvas {
    /// OpenGL context.
    pub context: Option<glutin::Context>,
    /// Texture for each head.
    pub textures: Vec<Option<glutin::Texture>>,
}

impl WdGlCanvas {
    /// Creates a new GL canvas.
    pub fn new(area: &GLArea) -> Self {
        Self {
            context: None,
            textures: Vec::new(),
        }
    }

    /// Makes the OpenGL context current.
    pub fn make_current(&mut self, area: &GLArea) -> Result<(), String> {
        gtk_gl_area_make_current(area);
        if let Some(err) = gtk_gl_area_get_error(area) {
            return Err(err.to_string());
        }
        Ok(())
    }

    /// Renders the scene.
    pub fn render(&mut self) {
        // Clear the viewport
        unsafe {
            gl::clear(gl::COLOR_BUFFER_BIT);
        }

        // Draw each head
        for (i, texture) in self.textures.iter_mut().enumerate() {
            if let Some(tex) = texture {
                self.draw_head(i as u32, tex);
            }
        }

        // Swap buffers
        unsafe {
            gl::swap_buffers();
        }
    }

    /// Draws a single head.
    fn draw_head(&self, index: u32, texture: &glutin::Texture) {
        unsafe {
            // Bind texture
            gl::bind_texture_2d(gl::TEXTURE_2D, index);
            gl::tex_image_2d(
                gl::TEXTURE_2D,
                0,
                gl::RGBA as i32,
                0,
                0,
                0,
                gl::RGBA,
                gl::UNSIGNED_BYTE,
                std::ptr::null(),
            );

            // Draw rectangle
            gl::draw_elements(gl::TRIANGLES, 6, gl::UNSIGNED_INT, std::ptr::null());
        }
    }
}

impl Drop for WdGlCanvas {
    fn drop(&mut self) {
        unsafe {
            for tex in &self.textures {
                if let Some(t) = tex {
                    gl::delete_textures(1, t.as_ptr());
                }
            }
        }
    }
}
