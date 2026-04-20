//! wdisplays - A graphical application for configuring displays in Wayland compositors.

#![allow(dead_code)]

use anyhow::Result;
use gtk::prelude::*;
use gtk::Application;

mod error;
mod state;

use error::WdError;

fn main() -> Result<(), WdError> {
    // Initialize logging
    tracing_subscriber::fmt().init();
    tracing::info!("Starting wdisplays");

    // Check if running on Wayland
    if std::env::var("WAYLAND_DISPLAY").is_err() {
        tracing::error!("This program is only usable on Wayland sessions");
        return Err(WdError::Wayland("Not running on Wayland".into()));
    }

    // Create application
    let app = Application::new(
        Some("com.github.swaywm.wdisplays"),
        gtk::gio::ApplicationFlags::empty(),
    );
    app.connect_activate(run);
    app.run();
    Ok(())
}

fn run(_app: &Application) {
    tracing::info!("wdisplays ready");
}
