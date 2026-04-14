//! Error types for wdisplays.
//!
//! This module defines comprehensive error types that cover all possible failure modes
//! in the application.

use thiserror::Error;

/// All error types that can occur in wdisplays.
#[derive(Error, Debug)]
pub enum WdError {
    /// Wayland protocol errors
    #[error("Wayland error: {0}")]
    Wayland(String),

    /// GTK/GUI errors
    #[error("GTK error: {0}")]
    Gtk(String),

    /// OpenGL/GPU errors
    #[error("GL error: {0}")]
    Gl(String),

    /// Output management errors
    #[error("Output management error: {0}")]
    Output(String),

    /// Configuration errors
    #[error("Configuration error: {0}")]
    Config(String),

    /// Serialization/Deserialization errors
    #[error("Serialization error: {0}")]
    Serialize(#[from] serde_json::Error),

    /// I/O errors
    #[error("IO error: {0}")]
    Io(std::io::Error),

    /// Frame capture errors
    #[error("Frame capture error: {0}")]
    Capture(String),

    /// Rendering errors
    #[error("Rendering error: {0}")]
    Render(String),

    /// Protocol generation errors
    #[error("Protocol error: {0}")]
    Protocol(String),
}

impl WdError {
    /// Creates a Wayland error with the given message.
    pub fn wayland(msg: impl Into<String>) -> Self {
        Self::Wayland(msg.into())
    }

    /// Creates a GTK error with the given message.
    pub fn gtk(msg: impl Into<String>) -> Self {
        Self::Gtk(msg.into())
    }

    /// Creates a GL error with the given message.
    pub fn gl(msg: impl Into<String>) -> Self {
        Self::Gl(msg.into())
    }

    /// Creates an output management error with the given message.
    pub fn output(msg: impl Into<String>) -> Self {
        Self::Output(msg.into())
    }

    /// Creates a configuration error with the given message.
    pub fn config(msg: impl Into<String>) -> Self {
        Self::Config(msg.into())
    }

    /// Creates a capture error with the given message.
    pub fn capture(msg: impl Into<String>) -> Self {
        Self::Capture(msg.into())
    }

    /// Creates a rendering error with the given message.
    pub fn render(msg: impl Into<String>) -> Self {
        Self::Render(msg.into())
    }

    /// Creates a protocol error with the given message.
    pub fn protocol(msg: impl Into<String>) -> Self {
        Self::Protocol(msg.into())
    }
}

/// Result type alias for wdisplays operations.
pub type WdResult<T> = Result<T, WdError>;
