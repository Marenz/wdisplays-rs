//! Logging utilities for wdisplays.
//!
//! This module provides logging setup and helper functions using the
//! `tracing` crate.

/// Initializes the logging system.
///
/// Sets up the tracing subscriber with the specified level.
pub fn init(level: tracing::Level) {
    tracing_subscriber::fmt()
        .with_max_level(level)
        .with_target(true)
        .with_thread_ids(true)
        .init();
}

/// Initializes logging with INFO level.
pub fn init_info() {
    init(tracing::Level::INFO)
}

/// Initializes logging with DEBUG level.
pub fn init_debug() {
    init(tracing::Level::DEBUG)
}

/// Logs an info message.
pub fn info(msg: impl Into<String>) {
    tracing::info!("{}", msg.into());
}

/// Logs a debug message.
pub fn debug(msg: impl Into<String>) {
    tracing::debug!("{}", msg.into());
}

/// Logs a warn message.
pub fn warn(msg: impl Into<String>) {
    tracing::warn!("{}", msg.into());
}

/// Logs an error message.
pub fn error(msg: impl Into<String>) {
    tracing::error!("{}", msg.into());
}

/// Logs a trace message.
pub fn trace(msg: impl Into<String>) {
    tracing::trace!("{}", msg.into());
}
