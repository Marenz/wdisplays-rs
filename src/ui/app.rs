//! GTK application setup.
//!
//! This module provides the main GTK application structure and window setup.

use glib::Propagation;
use gtk::prelude::*;
use gtk::{Application, Window};
use std::sync::Arc;

use crate::state::WdState;

/// Creates the main GTK application.
pub fn create_application() -> Application {
    Application::new(
        Some("com.github.swaywm.wdisplays"),
        gtk::gio::ApplicationFlags::empty(),
    )
}

/// Runs the GTK application.
pub fn run_app(state: Arc<std::sync::Mutex<WdState>>) {
    let app = create_application();
    app.connect_activate(move |_| {
        setup_window(&state);
    });
    app.run();
}

/// Sets up the main application window.
pub fn setup_window(state: &Arc<std::sync::Mutex<WdState>>) -> Window {
    let window = Window::new(gtk::WindowType::Toplevel);
    window.set_title("wdisplays");
    window.set_default_size(1200, 800);
    window.set_resizable(true);

    // Connect delete event
    window.connect_delete_event(|_, _| {
        tracing::info!("wdisplays closing");
        Propagation::Proceed
    });

    // Set up the UI
    let overlay = setup_main_overlay(state);
    window.add(&overlay);

    window
}

/// Sets up the main overlay widget containing the canvas and UI elements.
fn setup_main_overlay(_state: &Arc<std::sync::Mutex<WdState>>) -> gtk::Overlay {
    let overlay = gtk::Overlay::new();

    // Create scrolled window for the canvas
    let scrolled = gtk::ScrolledWindow::new(None::<&gtk::Adjustment>, None::<&gtk::Adjustment>);
    scrolled.set_min_content_height(0);

    // Create GL area for rendering
    let canvas = gtk::GLArea::new();

    // Connect GL area signals
    canvas.connect_realize(move |_| {
        // TODO: Implement rendering
    });

    canvas.connect_unrealize(move |_| {});

    canvas.connect_draw(move |_, _| Propagation::Proceed);

    scrolled.add(&canvas);

    // Add canvas to overlay
    overlay.add_overlay(&canvas);
    overlay.add(&scrolled);

    overlay
}
