//! wdisplays - A graphical application for configuring displays in Wayland compositors.

use anyhow::Result;
use gtk::prelude::*;
use gtk::Application;

mod error;
mod state;
mod ui;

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

    // Initialize GTK before any widget creation
    if gtk::init().is_err() {
        tracing::error!("Failed to initialize GTK");
        return Err(WdError::gtk("Failed to initialize GTK"));
    }

    // Create application
    let app = Application::new(
        Some("com.github.swaywm.wdisplays"),
        gtk::gio::ApplicationFlags::empty(),
    );

    let mut state = state::WdState::new();
    state.init_gtk_widgets();
    let state = std::sync::Arc::new(std::sync::Mutex::new(state));

    app.connect_activate(move |app| {
        let window = ui::app::setup_window(&state);
        window.set_application(Some(app));
        window.show();
    });

    app.run();
    Ok(())
}
