//! wdisplays - A graphical application for configuring displays in Wayland compositors.

use gtk::prelude::*;

mod error;
mod state;
mod ui;

use error::WdError;

fn main() -> Result<(), WdError> {
    // Initialize logging
    tracing_subscriber::fmt().init();
    tracing::info!("Starting wdisplays");

    // Use demo mode if WDISPLAYS_DEMO is set or not on Wayland
    let use_demo =
        std::env::var("WDISPLAYS_DEMO").is_ok() || std::env::var("WAYLAND_DISPLAY").is_err();

    if !use_demo && std::env::var("WAYLAND_DISPLAY").is_err() {
        tracing::error!("This program is only usable on Wayland sessions");
        return Err(WdError::Wayland("Not running on Wayland".into()));
    }

    // Initialize GTK before any widget creation
    if gtk::init().is_err() {
        tracing::error!("Failed to initialize GTK");
        return Err(WdError::gtk("Failed to initialize GTK"));
    }

    // Create application
    let app = gtk::Application::new(
        Some("com.github.swaywm.wdisplays"),
        gtk::gio::ApplicationFlags::empty(),
    );

    let mut state = state::WdState::new();
    state.init_gtk_widgets();

    if use_demo {
        tracing::info!("Running in demo mode with fake outputs");
        ui::demo::add_demo_outputs(&mut state);
    }

    let state = std::sync::Arc::new(std::sync::Mutex::new(state));

    app.connect_activate(move |app| {
        let window = ui::app::setup_window(&state);

        // Populate forms from detected/demo outputs
        ui::update::ui_reset_heads(&state);

        window.set_application(Some(app));
        window.show_all();
    });

    app.run();
    Ok(())
}
