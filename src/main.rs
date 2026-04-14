//! wdisplays - A graphical application for configuring displays in Wayland compositors.
//!
//! This is the main entry point for the application. It sets up the GTK application,
//! initializes Wayland protocols, and starts the main event loop.

use anyhow::Result;
use gtk::prelude::*;
use gtk::{Application, ApplicationFlags,gio};
use std::sync::Arc;
use tracing::info;

mod error;
mod protocol;
mod rendering;
mod state;
mod ui;
mod utils;

use error::WdError;
use state::{WdState, constants};

/// Main entry point.
fn main() {
    // Initialize logging
    utils::log::init_info().unwrap_or_else(|e| {
        eprintln!("Failed to initialize logging: {}", e);
    });

    info!("Starting wdisplays");

    // Check if running on Wayland
    if !is_wayland() {
        eprintln!("This program is only usable on Wayland sessions.");
        std::process::exit(1);
    }

    // Run the GTK application
    let app = Application::new(Some("com.github.swaywm.wdisplays"), ApplicationFlags::FLAGS);
    app.connect_activate(run);
    app.run();
}

/// Checks if we're running on a Wayland display.
fn is_wayland() -> bool {
    let display = gdk::Display::default();
    display.is_some_and(|d| d.is_wayland())
}

/// Runs the application when activated.
fn run(_app: &Application) {
    // Create the application state
    let state = Arc::new(Mutex::new(WdState::new()));

    // Set up the GTK application window
    let window = setup_window(&state);

    // Set up the UI
    setup_ui(&state, &window);

    // Initialize Wayland protocols
    if let Err(e) = init_wayland(&state) {
        utils::log::error(format!("Failed to initialize Wayland: {}", e));
        show_error(&state, &e.to_string());
    }

    // Start the output management listener
    if let Err(e) = start_output_listener(&state) {
        utils::log::error(format!("Failed to start output listener: {}", e));
    }

    info!("wdisplays ready");
}

/// Sets up the GTK window.
fn setup_window(state: &Arc<Mutex<WdState>>) -> gtk::prelude::GtkWindow {
    let window = gtk::prelude::GtkWindow::new();
    window.set_title("wdisplays");
    window.set_default_size(1200, 800);
    window.set_resizable(true);

    // Add delete event handler
    window.connect_delete_event(|_, _| {
        utils::log::info("wdisplays closing");
        gtk::Inhibit(true)
    });

    window
}

/// Sets up the UI components.
fn setup_ui(state: &Arc<Mutex<WdState>>, window: &gtk::prelude::GtkWindow) {
    // Create main boxes
    let header_stack = gtk::prelude::GtkStack::new();
    let stack = gtk::prelude::GtkBox::new();
    let scroller = gtk::prelude::GtkScrolledWindow::new();
    let overlay = gtk::prelude::GtkOverlay::new();

    // Set up the GL area
    let canvas = gtk::prelude::GtkGLArea::new();
    canvas.set_gl_version(gtk::prelude::GLVersion::Version33);

    // Connect GL area signals
    canvas.connect_realize(move |_widget, data| {
        let state = data.downcast_ref::<Arc<Mutex<WdState>>>().unwrap().clone();
        gtk_gl_area_make_current(&canvas);
        if let Some(err) = gtk_gl_area_get_error(&canvas) {
            utils::log::error(format!("GL error: {}", err));
        }
        // TODO: Initialize GL
        gtk::Inhibit(false)
    });

    canvas.connect_unrealize(move |_widget, data| {
        let state = data.downcast_ref::<Arc<Mutex<WdState>>>().unwrap().clone();
        gtk_gl_area_make_current(&canvas);
        if let Some(err) = gtk_gl_area_get_error(&canvas) {
            utils::log::error(format!("GL error: {}", err));
        }
        // TODO: Cleanup GL
        gtk::Inhibit(false)
    });

    canvas.connect_draw(move |_area, _context, data| {
        let state = data.downcast_ref::<Arc<Mutex<WdState>>>().unwrap().clone();
        // TODO: Render scene
        gtk::Inhibit(false)
    });

    // Set up scrolled window
    scroller.add(&canvas);
    scroller.set_min_content_height(true);

    // Set up overlay
    overlay.add_overlay(&canvas);
    overlay.add(&scroller);

    // Add to window
    window.add(&overlay);
}

/// Initializes Wayland protocols.
fn init_wayland(state: &Arc<Mutex<WdState>>) -> Result<(), WdError> {
    let display = gdk::Display::default().ok_or_else(|| {
        WdError::Wayland("No default GDK display".into())
    })?;

    let wl_display = gdk_wayland_display_get_wl_display(&display).ok_or_else(|| {
        WdError::Wayland("No Wayland display".into())
    })?;

    // TODO: Get Wayland globals and create protocol instances
    // xdg_output_manager
    // output_manager
    // copy_manager
    // layer_shell
    // shm

    Ok(())
}

/// Starts listening for output management events.
fn start_output_listener(state: &Arc<Mutex<WdState>>) -> Result<(), WdError> {
    // TODO: Connect to output manager events
    // This would register callbacks for:
    // - output added
    // - output removed
    // - output state changed
    // - output geometry changed
    // - output mode changed
    // - output ready

    Ok(())
}

/// Shows an error message to the user.
fn show_error(state: &Arc<Mutex<WdState>>, message: &str) {
    // TODO: Create error dialog
    utils::log::error(message);
}

// Wayland helper functions (these would be implemented via FFI or a better integration)
#[allow(unused)]
fn gdk_wayland_display_get_wl_display(display: &gdk::prelude::GdkDisplay) -> Option<wayland_client::WlDisplay> {
    // This would need proper integration with wayland-client
    None
}
