//! GTK application setup for wdisplays.
//!
//! Creates the main UI hierarchy programmatically, matching the original C version:
//! - HeaderBar with zoom controls and menu
//! - Paned: canvas (left) | output forms (right)
//! - InfoBar for errors
//! - Stack with per-output forms

use glib::Propagation;
use gtk::prelude::*;
use gtk::{Orientation, PolicyType, StackTransitionType, WindowType};
use std::sync::Arc;

use crate::state::WdState;

/// Creates and returns a fully wired-up main window.
pub fn setup_window(state: &Arc<std::sync::Mutex<WdState>>) -> gtk::Window {
    let window = gtk::Window::new(WindowType::Toplevel);
    window.set_title("wdisplays");
    window.set_default_size(1200, 800);

    // === HEADER BAR ===
    let headerbar = gtk::HeaderBar::new();
    headerbar.set_show_close_button(true);
    headerbar.set_title(Some("wdisplays"));

    // Zoom controls
    let zoom_out_btn =
        gtk::Button::from_icon_name(Some("zoom-out-symbolic"), gtk::IconSize::Button);
    zoom_out_btn.set_tooltip_text(Some("Zoom Out"));
    zoom_out_btn.connect_clicked({
        let state = state.clone();
        move |_| zoom_out(&state)
    });

    let zoom_reset_btn = gtk::Button::with_label("100%");
    zoom_reset_btn.set_tooltip_text(Some("Reset Zoom"));
    zoom_reset_btn.connect_clicked({
        let state = state.clone();
        move |_| zoom_reset(&state)
    });

    let zoom_in_btn = gtk::Button::from_icon_name(Some("zoom-in-symbolic"), gtk::IconSize::Button);
    zoom_in_btn.set_tooltip_text(Some("Zoom In"));
    zoom_in_btn.connect_clicked({
        let state = state.clone();
        move |_| zoom_in(&state)
    });

    let zoom_box = gtk::Box::new(Orientation::Horizontal, 0);
    zoom_box.pack_start(&zoom_out_btn, false, false, 0);
    zoom_box.pack_start(&zoom_reset_btn, false, false, 0);
    zoom_box.pack_start(&zoom_in_btn, false, false, 0);

    headerbar.pack_start(&zoom_box);

    // Menu button
    let menu_button = gtk::MenuButton::new();
    let menu_icon = gtk::Image::from_icon_name(Some("open-menu-symbolic"), gtk::IconSize::Button);
    menu_button.add(&menu_icon);
    let menu_popover = create_menu_popover(state);
    menu_button.set_popover(Some(&menu_popover));
    headerbar.pack_end(&menu_button);

    window.set_titlebar(Some(&headerbar));

    // === MAIN CONTENT ===
    let main_box = gtk::Box::new(Orientation::Vertical, 0);

    // Info bar (hidden by default)
    let info_bar = gtk::InfoBar::new();
    info_bar.set_message_type(gtk::MessageType::Error);
    info_bar.set_show_close_button(true);
    info_bar.set_no_show_all(true);
    info_bar.set_visible(false);

    let info_label = gtk::Label::new(None);
    info_label.set_wrap(true);
    info_label.set_halign(gtk::Align::Start);
    let info_content = info_bar.content_area();
    info_content.pack_start(&info_label, true, true, 0);

    info_bar.connect_response({
        let info_bar = info_bar.clone();
        move |_, _| {
            info_bar.set_visible(false);
        }
    });

    main_box.pack_start(&info_bar, false, true, 0);

    // Paned: canvas (left) | forms (right)
    let paned = gtk::Paned::new(Orientation::Horizontal);
    paned.set_position(800);

    // Left: Canvas in scrolled window
    let canvas_scroller =
        gtk::ScrolledWindow::new(None::<&gtk::Adjustment>, None::<&gtk::Adjustment>);
    canvas_scroller.set_policy(PolicyType::Automatic, PolicyType::Automatic);
    canvas_scroller.set_min_content_width(400);
    canvas_scroller.set_min_content_height(300);

    // Placeholder for now - will be replaced with GLArea
    let canvas_placeholder = gtk::Label::new(Some(
        "Display preview area\n\n\
         Connect outputs to see them here.\n\
         Drag to reposition, scroll to zoom.",
    ));
    canvas_placeholder.set_margin(20);
    canvas_scroller.add(&canvas_placeholder);

    paned.add1(&canvas_scroller);

    // Right: Form panel with stack switcher
    let forms_box = gtk::Box::new(Orientation::Vertical, 0);

    let stack = gtk::Stack::new();
    stack.set_transition_type(StackTransitionType::Crossfade);

    let switcher = gtk::StackSwitcher::new();
    switcher.set_stack(Some(&stack));

    // Placeholder page
    let no_outputs = gtk::Label::new(Some(
        "No outputs connected.\n\n\
         Connect a display to configure it.",
    ));
    no_outputs.set_margin(20);
    no_outputs.set_wrap(true);
    stack.add_titled(&no_outputs, "no-outputs", "No Outputs");

    forms_box.pack_start(&switcher, false, false, 4);
    forms_box.pack_start(&stack, true, true, 0);

    paned.add2(&forms_box);

    main_box.pack_start(&paned, true, true, 0);

    window.add(&main_box);

    // Connect delete event
    window.connect_delete_event(|_, _| {
        tracing::info!("wdisplays closing");
        Propagation::Proceed
    });

    // Store widgets in state
    {
        let mut s = state.lock().unwrap();
        s.stack = Some(stack);
        s.scroller = Some(canvas_scroller);
        s.info_bar = Some(info_bar);
        s.info_label = Some(info_label);
        s.zoom_out = Some(zoom_out_btn);
        s.zoom_reset = Some(zoom_reset_btn);
        s.zoom_in = Some(zoom_in_btn);
        s.menu_button = Some(menu_button);
    }

    tracing::debug!("Window setup complete");
    window
}

// === Zoom controls ===

fn zoom_out(state: &Arc<std::sync::Mutex<WdState>>) {
    let mut s = state.lock().unwrap();
    s.zoom = (s.zoom / 0.75).min(1000.0);
    tracing::debug!("Zoom out: {:.0}%", s.zoom * 100.0);
    // TODO: update zoom_reset label and re-render
}

fn zoom_in(state: &Arc<std::sync::Mutex<WdState>>) {
    let mut s = state.lock().unwrap();
    s.zoom = (s.zoom * 0.75).max(0.001);
    tracing::debug!("Zoom in: {:.0}%", s.zoom * 100.0);
}

fn zoom_reset(state: &Arc<std::sync::Mutex<WdState>>) {
    let mut s = state.lock().unwrap();
    s.zoom = 0.1; // DEFAULT_ZOOM from original
    tracing::debug!("Zoom reset: {:.0}%", s.zoom * 100.0);
}

// === Menu ===

fn create_menu_popover(state: &Arc<std::sync::Mutex<WdState>>) -> gtk::Popover {
    let menu_box = gtk::Box::new(Orientation::Vertical, 6);
    menu_box.set_margin_start(10);
    menu_box.set_margin_end(10);
    menu_box.set_margin_top(10);
    menu_box.set_margin_bottom(10);

    let auto_apply_btn = gtk::CheckButton::with_label("_Automatically Apply Changes");
    auto_apply_btn.set_use_underline(true);
    auto_apply_btn.connect_toggled({
        let state = state.clone();
        move |btn| {
            let mut s = state.lock().unwrap();
            s.autoapply = btn.is_active();
            tracing::debug!(
                "Auto-apply {}",
                if s.autoapply { "enabled" } else { "disabled" }
            );
        }
    });
    menu_box.pack_start(&auto_apply_btn, true, true, 0);

    let capture_btn = gtk::CheckButton::with_label("Show Screen Contents");
    capture_btn.connect_toggled({
        let state = state.clone();
        move |btn| {
            let mut s = state.lock().unwrap();
            s.capture = btn.is_active();
            tracing::debug!("Capture {}", if s.capture { "enabled" } else { "disabled" });
        }
    });
    menu_box.pack_start(&capture_btn, true, true, 0);

    let overlay_btn = gtk::CheckButton::with_label("Overlay Screen Names");
    overlay_btn.connect_toggled({
        let state = state.clone();
        move |btn| {
            let mut s = state.lock().unwrap();
            s.show_overlay = btn.is_active();
            tracing::debug!(
                "Overlay {}",
                if s.show_overlay { "shown" } else { "hidden" }
            );
        }
    });
    menu_box.pack_start(&overlay_btn, true, true, 0);

    let popover = gtk::Popover::new(None::<&gtk::Widget>);
    popover.add(&menu_box);
    popover
}
