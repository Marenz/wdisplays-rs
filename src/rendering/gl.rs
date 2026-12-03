//! OpenGL operations for wdisplays.
//!
//! This module provides low-level OpenGL operations used for rendering
//! display previews in the Wayland compositor.

use gl::types::*;

/// OpenGL context wrapper.
pub struct WdGlContext {
    /// Whether OpenGL is initialized.
    pub initialized: bool,
}

impl WdGlContext {
    pub fn new() -> Self {
        Self { initialized: false }
    }

    /// Initializes OpenGL extensions and shaders.
    pub unsafe fn initialize(&mut self) {
        let loader: fn(&str) -> *const std::ffi::c_void = |name: &str| {
            // Wrap in an Option so we can safely convert.
            // The returned pointer must not be freed (GL manages its own).
            // This is safe because GL function names are static.
            let cstr = std::ffi::CString::new(name).unwrap();
            let ptr = cstr.into_raw() as *const std::ffi::c_void;
            ptr
        };
        gl::load_with(loader);
        self.initialized = true;
    }
}

/// OpenGL shader.
#[derive(Debug)]
pub struct WdShader {
    /// Shader program ID.
    pub program: GLuint,
    /// Shader type.
    pub shader_type: GLenum,
}

impl WdShader {
    /// Creates a new shader from source code.
    pub fn new(shader_type: GLenum, source: &str) -> Result<Self, String> {
        unsafe {
            let shader = gl::CreateShader(shader_type);
            let source_ptr = source.as_ptr() as *const GLchar;
            let len = source.len() as GLint;
            gl::ShaderSource(shader, 1, &source_ptr, &len);
            gl::CompileShader(shader);

            let mut success = gl::FALSE as GLint;
            gl::GetShaderiv(shader, gl::COMPILE_STATUS, &mut success);

            if success != gl::TRUE as GLint {
                let mut info_log = Vec::with_capacity(512);
                let mut info_len = 0;
                gl::GetShaderiv(shader, gl::INFO_LOG_LENGTH, &mut info_len);
                gl::GetShaderInfoLog(
                    shader,
                    info_len,
                    std::ptr::null_mut(),
                    info_log.as_mut_ptr() as *mut GLchar,
                );
                return Err(String::from_utf8_lossy(&info_log).to_string());
            }

            Ok(Self {
                program: shader,
                shader_type,
            })
        }
    }

    /// Deletes the shader.
    pub fn delete(&self) {
        unsafe {
            gl::DeleteShader(self.program);
        }
    }
}

/// OpenGL program.
#[derive(Debug)]
pub struct WdProgram {
    /// Program ID.
    pub program: GLuint,
}

impl WdProgram {
    /// Creates a program from vertex and fragment shaders.
    pub fn link(vertex_shader: &WdShader, fragment_shader: &WdShader) -> Result<Self, String> {
        unsafe {
            let program = gl::CreateProgram();
            gl::AttachShader(program, vertex_shader.program);
            gl::AttachShader(program, fragment_shader.program);
            gl::LinkProgram(program);

            let mut success = gl::FALSE as GLint;
            gl::GetProgramiv(program, gl::LINK_STATUS, &mut success);

            if success != gl::TRUE as GLint {
                let mut info_log = Vec::with_capacity(512);
                let mut info_len = 0;
                gl::GetProgramiv(program, gl::INFO_LOG_LENGTH, &mut info_len);
                gl::GetProgramInfoLog(
                    program,
                    info_len,
                    std::ptr::null_mut(),
                    info_log.as_mut_ptr() as *mut GLchar,
                );
                return Err(String::from_utf8_lossy(&info_log).to_string());
            }

            Ok(Self { program })
        }
    }

    /// Activates the program.
    pub fn use_program(&self) {
        unsafe {
            gl::UseProgram(self.program);
        }
    }

    /// Deletes the program.
    pub fn delete(&self) {
        unsafe {
            gl::DeleteProgram(self.program);
        }
    }

    /// Returns the location of a uniform variable.
    pub fn uniform_location(&self, name: &str) -> Option<GLint> {
        unsafe {
            let name_bytes = name.as_bytes();
            let location =
                gl::GetUniformLocation(self.program, name_bytes.as_ptr() as *const GLchar);
            if location >= 0 {
                Some(location)
            } else {
                None
            }
        }
    }
}

/// OpenGL texture.
#[derive(Debug)]
pub struct WdTexture {
    /// Texture ID.
    pub texture: GLuint,
    /// Texture width.
    pub width: usize,
    /// Texture height.
    pub height: usize,
    /// Stride in bytes.
    pub stride: usize,
}

impl WdTexture {
    /// Creates a new texture.
    pub fn new() -> Self {
        unsafe {
            let mut texture = 0;
            gl::GenTextures(1, &mut texture);
            Self {
                texture,
                width: 0,
                height: 0,
                stride: 0,
            }
        }
    }

    /// Sets texture data.
    pub fn set_data(&mut self, width: usize, height: usize, data: &[u8]) {
        unsafe {
            self.width = width;
            self.height = height;
            self.stride = width * 4; // RGBA

            gl::BindTexture(gl::TEXTURE_2D, self.texture);
            gl::TexParameteri(gl::TEXTURE_2D, gl::TEXTURE_MIN_FILTER, gl::LINEAR as i32);
            gl::TexParameteri(gl::TEXTURE_2D, gl::TEXTURE_MAG_FILTER, gl::LINEAR as i32);
            gl::TexParameteri(gl::TEXTURE_2D, gl::TEXTURE_WRAP_S, gl::CLAMP_TO_EDGE as i32);
            gl::TexParameteri(gl::TEXTURE_2D, gl::TEXTURE_WRAP_T, gl::CLAMP_TO_EDGE as i32);

            gl::TexImage2D(
                gl::TEXTURE_2D,
                0,
                gl::RGBA as i32,
                width as i32,
                height as i32,
                0,
                gl::RGBA,
                gl::UNSIGNED_BYTE,
                data.as_ptr() as *const GLvoid,
            );
        }
    }

    /// Deletes the texture.
    pub fn delete(&self) {
        unsafe {
            gl::DeleteTextures(1, &self.texture);
        }
    }
}

impl Default for WdTexture {
    fn default() -> Self {
        Self::new()
    }
}

/// Vertex buffer type for rendering.
#[derive(Debug, Clone, Copy)]
pub enum WdVertexBufferType {
    /// Colored vertices (for lines/borders).
    Color = 0,
    /// Textured vertices (for screenshot previews).
    Texture = 1,
    /// Pattern vertices (for transform previews).
    Pattern = 2,
}

/// OpenGL vertex buffer object.
#[derive(Debug)]
pub struct WdVertexBuffer {
    /// Buffer ID.
    pub vbo: GLuint,
    /// Vertex count.
    pub vertex_count: usize,
    /// Buffer type.
    pub buffer_type: WdVertexBufferType,
}

impl WdVertexBuffer {
    /// Creates a new vertex buffer.
    pub fn new(type_: WdVertexBufferType) -> Self {
        unsafe {
            let mut vbo = 0;
            gl::GenBuffers(1, &mut vbo);
            Self {
                vbo,
                vertex_count: 0,
                buffer_type: type_,
            }
        }
    }

    /// Sets vertex data.
    pub fn set_data<T>(&mut self, data: &[T], vertex_count: usize) {
        unsafe {
            self.vertex_count = vertex_count;
            gl::BindBuffer(gl::ARRAY_BUFFER, self.vbo);
            gl::BufferData(
                gl::ARRAY_BUFFER,
                (data.len() * std::mem::size_of::<T>()) as GLsizeiptr,
                data.as_ptr() as *const GLvoid,
                gl::STATIC_DRAW,
            );
        }
    }

    /// Deletes the buffer.
    pub fn delete(&self) {
        unsafe {
            gl::DeleteBuffers(1, &self.vbo);
        }
    }
}

impl Default for WdVertexBuffer {
    fn default() -> Self {
        Self::new(WdVertexBufferType::Color)
    }
}
