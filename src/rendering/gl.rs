//! OpenGL operations for wdisplays.
//!
//! This module provides low-level OpenGL operations used for rendering.

use std::ffi::CStr;
use std::os::raw::c_int;

/// OpenGL context wrapper.
pub struct WdGlContext {
    /// Raw OpenGL context pointer.
    pub context: *mut std::ffi::c_void,
}

impl WdGlContext {
    /// Creates a new GL context.
    pub fn new() -> Option<Self> {
        // TODO: Create actual GL context
        None
    }

    /// Makes the context current.
    pub fn make_current(&self) -> Result<(), String> {
        // TODO: Make context current
        Ok(())
    }

    /// Gets the OpenGL version.
    pub fn version(&self) -> Option<(u8, u8)> {
        // TODO: Get version
        None
    }
}

impl Drop for WdGlContext {
    fn drop(&mut self) {
        // TODO: Destroy context
    }
}

/// OpenGL shader.
pub struct WdShader {
    /// Shader program ID.
    pub program: c_int,
    /// Shader type.
    pub shader_type: gl::types::ShaderType,
}

impl WdShader {
    /// Creates a new shader.
    pub fn new(shader_type: gl::types::ShaderType, source: &str) -> Result<Self, String> {
        // TODO: Create shader
        Ok(Self {
            program: 0,
            shader_type,
        })
    }

    /// Compiles the shader source.
    pub fn compile(&mut self, source: &str) -> Result<(), String> {
        // TODO: Compile shader
        Ok(())
    }

    /// Gets shader info log.
    pub fn get_info_log(&self) -> Option<String> {
        // TODO: Get info log
        None
    }
}

impl Drop for WdShader {
    fn drop(&mut self) {
        // TODO: Delete shader
    }
}

/// OpenGL program.
pub struct WdProgram {
    /// Program ID.
    pub program: c_int,
}

impl WdProgram {
    /// Creates a new program from shaders.
    pub fn new(shaders: &[WdShader]) -> Result<Self, String> {
        // TODO: Create program
        Ok(Self { program: 0 })
    }

    /// Uses the program.
    pub fn use_program(&self) {
        // TODO: Use program
    }

    /// Gets program info log.
    pub fn get_info_log(&self) -> Option<String> {
        // TODO: Get info log
        None
    }
}

impl Drop for WdProgram {
    fn drop(&mut self) {
        // TODO: Delete program
    }
}

/// OpenGL texture.
pub struct WdTexture {
    /// Texture ID.
    pub texture: c_int,
    /// Texture width.
    pub width: usize,
    /// Texture height.
    pub height: usize,
}

impl WdTexture {
    /// Creates a new texture.
    pub fn new() -> Result<Self, String> {
        // TODO: Create texture
        Ok(Self {
            texture: 0,
            width: 0,
            height: 0,
        })
    }

    /// Uploads image data to the texture.
    pub fn upload_image(&self, data: &[u8]) -> Result<(), String> {
        // TODO: Upload image
        Ok(())
    }
}

impl Drop for WdTexture {
    fn drop(&mut self) {
        // TODO: Delete texture
    }
}

/// OpenGL buffer.
pub struct WdBuffer {
    /// Buffer ID.
    pub buffer: c_int,
    /// Buffer size.
    pub size: usize,
}

impl WdBuffer {
    /// Creates a new buffer.
    pub fn new(size: usize) -> Result<Self, String> {
        // TODO: Create buffer
        Ok(Self { buffer: 0, size })
    }

    /// Uploads data to the buffer.
    pub fn upload_data(&self, data: &[u8]) -> Result<(), String> {
        // TODO: Upload data
        Ok(())
    }
}

impl Drop for WdBuffer {
    fn drop(&mut self) {
        // TODO: Delete buffer
    }
}

/// OpenGL viewport settings.
pub struct WdViewport {
    /// Viewport x.
    pub x: i32,
    /// Viewport y.
    pub y: i32,
    /// Viewport width.
    pub width: i32,
    /// Viewport height.
    pub height: i32,
}

impl Default for WdViewport {
    fn default() -> Self {
        Self {
            x: 0,
            y: 0,
            width: 800,
            height: 600,
        }
    }
}

/// OpenGL state settings.
pub struct WdGlState {
    /// Color mask.
    pub color_mask: [bool; 4],
    /// Depth test enabled.
    pub depth_test: bool,
    /// Blend enabled.
    pub blend: bool,
}

impl Default for WdGlState {
    fn default() -> Self {
        Self {
            color_mask: [true; 4],
            depth_test: false,
            blend: false,
        }
    }
}

/// OpenGL renderer information.
pub struct WdGlRenderer {
    /// Renderer vendor.
    pub vendor: String,
    /// Renderer renderer.
    pub renderer: String,
    /// Renderer version.
    pub version: String,
    /// GLSL version.
    pub glsl_version: String,
}

impl WdGlRenderer {
    /// Gets the renderer information.
    pub fn get() -> Option<Self> {
        // TODO: Get renderer info
        None
    }
}
