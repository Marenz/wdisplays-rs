//! Logging utilities for wdisplays.
//!
//! This module provides logging setup and helper functions using the
//! `tracing` crate.

/// Initializes the logging system.
///
/// Sets up the tracing subscriber with the specified level.
pub fn init(level: tracing::Level) -> Result<(), anyhow::Error> {
    tracing_subscriber::fmt()
        .with_max_level(level)
        .with_target(true)
        .with_thread_ids(true)
        .init();
    Ok(())
}

/// Initializes logging with INFO level.
pub fn init_info() -> Result<(), anyhow::Error> {
    init(tracing::Level::INFO)
}

/// Initializes logging with DEBUG level.
pub fn init_debug() -> Result<(), anyhow::Error> {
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

/// Sets the log level.
pub fn set_level(level: tracing::Level) -> Result<(), tracing_subscriber::fmt::Error> {
    tracing_subscriber::fmt().with_max_level(level).init()
}

/// Gets the current log level.
pub fn level() -> tracing::Level {
    tracing::level_filters::LevelFilter::from_env("WDISPLAYS_LOG").unwrap_or(tracing::Level::INFO)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_log_functions() {
        // These tests just verify the functions compile
        let _ = init(tracing::Level::INFO);
        info!("test");
        debug!("test");
        warn!("test");
        error!("test");
        trace!("test");
    }
}
