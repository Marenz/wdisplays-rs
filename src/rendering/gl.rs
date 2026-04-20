//! OpenGL operations for wdisplays.
//!
//! This module provides low-level OpenGL operations used for rendering.

use std::os::raw::c_int;

/// OpenGL context wrapper.
pub struct WdGlContext {
    /// Raw OpenGL context pointer.
    pub context: *mut std::ffi::c_void,
}

impl WdGlContext {
    /// Creates a new GL context.
    pub fn new() -> Option<Self> {
        None
    }
}

/// OpenGL shader.
pub struct WdShader {
    /// Shader program ID.
    pub program: c_int,
    /// Shader type.
    pub shader_type: wgpu::ShaderStages,
}

impl WdShader {
    /// Creates a new shader.
    pub fn new(shader_type: wgpu::ShaderStages) -> Self {
        Self {
            program: 0,
            shader_type,
        }
    }
}

/// OpenGL program.
pub struct WdProgram {
    /// Program ID.
    pub program: c_int,
}

impl WdProgram {
    /// Creates a new program.
    pub fn new() -> Self {
        Self { program: 0 }
    }
}

/// OpenGL texture.
pub struct WdTexture {
    /// Texture ID.
    pub texture: Option<wgpu::Texture>,
    /// Texture width.
    pub width: usize,
    /// Texture height.
    pub height: usize,
}

impl WdTexture {
    /// Creates a new texture.
    pub fn new() -> Self {
        Self {
            texture: None,
            width: 0,
            height: 0,
        }
    }
}
