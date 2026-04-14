//! GTK application setup.
//!
//! This module provides the main GTK application structure and window setup.

use gtk::prelude::*;
use gtk::Application;
use gtk::ApplicationFlags;
use std::sync::Arc;

use crate::state::WdState;

/// Creates the main GTK application.
pub fn create_application() -> Application {
    Application::new(Some("com.github.swaywm.wdisplays"), ApplicationFlags::FLAGS)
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
pub fn setup_window(state: &Arc<std::sync::Mutex<WdState>>) -> gtk::Window {
    let window = gtk::Window::new(gtk::WindowType::Toplevel);
    window.set_title("wdisplays");
    window.set_default_size(1200, 800);
    window.set_resizable(true);

    // Connect delete event
    window.connect_delete_event(|_, _| {
        tracing::info!("wdisplays closing");
        gtk::Inhibit(true)
    });

    // Set up the UI
    let overlay = setup_main_overlay(state);
    window.add(&overlay);

    window
}

/// Sets up the main overlay widget containing the canvas and UI elements.
fn setup_main_overlay(state: &Arc<std::sync::Mutex<WdState>>) -> gtk::Overlay {
    let overlay = gtk::Overlay::new();

    // Create scrolled window for the canvas
    let scrolled = gtk::ScrolledWindow::new(None, None);
    scrolled.set_min_content_height(true);

    // Create GL area for rendering
    let canvas = gtk::GLArea::new();
    canvas.set_gl_version(gtk::GLVersion::Version33);

    // Connect GL area signals
    canvas.connect_realize(move |_widget, data| {
        let state = data
            .downcast_ref::<Arc<std::sync::Mutex<WdState>>>()
            .unwrap()
            .clone();
        gtk_gl_area_make_current(&canvas);
        if let Some(err) = gtk_gl_area_get_error(&canvas) {
            tracing::error!("GL error: {}", err);
        }
        gtk::Inhibit(false)
    });

    canvas.connect_unrealize(move |_widget, data| {
        let state = data
            .downcast_ref::<Arc<std::sync::Mutex<WdState>>>()
            .unwrap()
            .clone();
        gtk_gl_area_make_current(&canvas);
        if let Some(err) = gtk_gl_area_get_error(&canvas) {
            tracing::error!("GL error: {}", err);
        }
        gtk::Inhibit(false)
    });

    canvas.connect_draw(move |_area, _context, data| {
        let state = data
            .downcast_ref::<Arc<std::sync::Mutex<WdState>>>()
            .unwrap()
            .clone();
        // TODO: Implement rendering
        gtk::Inhibit(false)
    });

    scrolled.add(&canvas);
    scrolled.set_hscrollbar_policy(gtk::PolicyType::Never);
    scrolled.set_vscrollbar_policy(gtk::PolicyType::Automatic);

    // Add canvas to overlay
    overlay.add_overlay(&canvas);
    overlay.add(&scrolled);

    overlay
}

/// Sets up the header bar with zoom controls and menu button.
pub fn setup_header_bar(state: &Arc<std::sync::Mutex<WdState>>) -> gtk::HeaderBar {
    let header = gtk::HeaderBar::new();

    // Left: Zoom controls
    let zoom_out = gtk::Button::new_with_label("−");
    let zoom_reset = gtk::Button::new_with_label("100%");
    let zoom_in = gtk::Button::new_with_label("+");

    header.pack_start(&zoom_out);
    header.pack_start(&zoom_reset);
    header.pack_start(&zoom_in);

    // Right: Menu button
    let menu_button = gtk::Button::new_with_label("☰");
    header.pack_end(&menu_button);

    header
}

/// Sets up the info bar for error messages.
pub fn setup_info_bar(state: &Arc<std::sync::Mutex<WdState>>) -> gtk::InfoBar {
    let info_bar = gtk::InfoBar::new();
    info_bar.set_role("info");
    info_bar.set_revealed(false);

    let label = gtk::Label::new(None);
    info_bar.add_child(&label);

    info_bar.connect_response_id(move |info_bar, response_id| {
        info_bar.set_revealed(false);
        gtk::Inhibit(false)
    });

    info_bar
}

/// Sets up the apply dialog.
pub fn setup_apply_dialog(state: &Arc<std::sync::Mutex<WdState>>) -> gtk::Dialog {
    let dialog = gtk::Dialog::new(None, gtk::WindowType::Popup);
    dialog.set_transient_for(&gtk::Window::default().expect("No parent window"));
    dialog.set_title("Apply Changes");
    dialog.set_modal(true);

    let label = gtk::Label::new(Some(&format!(
        "Changes have been made. Do you want to apply them now?\n\n\
             Make sure you have checked the settings and that they are correct.",
    )));
    label.set_line_wrap(true);

    let hbox = gtk::Box::new(gtk::Orientation::Horizontal, 10);
    hbox.pack_start(&label, true, true, 0);

    let apply_button = gtk::Button::new_with_label("Apply");
    let cancel_button = gtk::Button::new_with_label("Cancel");

    hbox.pack_end(&apply_button, false, false, 0);
    hbox.pack_end(&cancel_button, false, false, 0);

    dialog.add_widget(&hbox);

    dialog
}
