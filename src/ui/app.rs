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

use crate::state::{WdPoint, WdState};
use crate::ui::update;

/// Creates and returns a fully wired-up main window.
pub fn setup_window(state: &Arc<std::sync::Mutex<WdState>>) -> gtk::Window {
    let window = gtk::Window::new(WindowType::Toplevel);
    window.set_title("wdisplays");
    window.set_default_size(1200, 800);

    // === HEADER BAR ===
    let headerbar = gtk::HeaderBar::new();
    headerbar.set_show_close_button(true);

    // Title/Apply stack in the center
    let header_stack = gtk::Stack::new();
    header_stack.set_transition_type(StackTransitionType::Crossfade);

    // Title page — just the app name
    let title_label = gtk::Label::new(Some("wdisplays"));
    title_label.set_halign(gtk::Align::Center);
    header_stack.add_titled(&title_label, "title", "title");

    // Apply page — spinner + Apply/Cancel buttons
    let apply_box = gtk::Box::new(Orientation::Horizontal, 8);
    apply_box.set_halign(gtk::Align::Center);

    let spinner = gtk::Spinner::new();
    apply_box.pack_start(&spinner, false, false, 0);

    let apply_btn = gtk::Button::with_label("Apply changes");
    apply_btn.set_image(Some(&gtk::Image::from_icon_name(
        Some("object-select-symbolic"),
        gtk::IconSize::Button,
    )));
    apply_btn.set_always_show_image(true);
    apply_btn.set_size_request(155, -1);
    let css = gtk::CssProvider::new();
    css.load_from_data(
        b"button {background-image:none;background-color:#ffb042;color:#211403;font-weight:bold;padding:6px 16px;border:2px solid #ffcc80;} button:hover {background-color:#ffc373;}",
    )
    .expect("valid Apply button style");
    apply_btn
        .style_context()
        .add_provider(&css, gtk::STYLE_PROVIDER_PRIORITY_APPLICATION);
    apply_btn.style_context().add_class("suggested-action");
    apply_btn.connect_clicked({
        let state = state.clone();
        move |_| {
            update::apply_state(&state);
        }
    });
    apply_box.pack_start(&apply_btn, false, false, 0);

    let cancel_btn = gtk::Button::with_label("Revert");
    cancel_btn.set_tooltip_text(Some(
        "Discard pending edits and restore the last loaded settings",
    ));
    let cancel_state = state.clone();
    cancel_btn.connect_clicked(move |_| {
        cancel_changes(&cancel_state);
    });
    apply_box.pack_start(&cancel_btn, false, false, 0);

    header_stack.add_titled(&apply_box, "apply", "apply");
    let trial = gtk::Box::new(Orientation::Horizontal, 8);
    let keep = gtk::Button::new();
    let keep_label = gtk::Label::new(Some("Keep current layout"));
    keep_label.set_width_chars(12);
    keep.add(&keep_label);
    let green = gtk::CssProvider::new();
    green.load_from_data(b"button {background-image:none;background-color:#237a46;padding:6px 12px;} label {color:white;font-weight:bold;text-shadow:none;}").unwrap();
    keep_label
        .style_context()
        .add_provider(&green, gtk::STYLE_PROVIDER_PRIORITY_APPLICATION);
    keep.style_context()
        .add_provider(&green, gtk::STYLE_PROVIDER_PRIORITY_APPLICATION);
    let revert = gtk::Button::new();
    let restore_label = gtk::Label::new(Some("Restore previous layout"));
    let restore_content = gtk::Box::new(Orientation::Horizontal, 4);
    let countdown = gtk::Label::new(None);
    restore_content.pack_start(&restore_label, false, false, 0);
    restore_content.pack_start(&countdown, false, false, 0);
    revert.add(&restore_content);
    revert.set_tooltip_text(Some("Click to restore now, or wait for the countdown."));
    let status_css = gtk::CssProvider::new();
    status_css.load_from_data(b"button {background-image:none;background-color:#ffce85;padding:6px 12px;} label {color:#261b09;font-weight:bold;text-shadow:none;}").unwrap();
    revert
        .style_context()
        .add_provider(&status_css, gtk::STYLE_PROVIDER_PRIORITY_APPLICATION);
    restore_label
        .style_context()
        .add_provider(&status_css, gtk::STYLE_PROVIDER_PRIORITY_APPLICATION);
    countdown
        .style_context()
        .add_provider(&status_css, gtk::STYLE_PROVIDER_PRIORITY_APPLICATION);
    keep.connect_clicked({
        let state = state.clone();
        move |_| {
            update::finish_trial(&state, true);
        }
    });
    revert.connect_clicked({
        let state = state.clone();
        move |_| {
            update::finish_trial(&state, false);
        }
    });
    trial.pack_start(&keep, false, false, 0);
    trial.pack_start(&revert, false, false, 0);
    header_stack.add_named(&trial, "trial");

    let headerbar_title_hbox = gtk::Box::new(Orientation::Horizontal, 0);
    headerbar_title_hbox.set_hexpand(true);
    headerbar_title_hbox.set_halign(gtk::Align::Center);
    headerbar_title_hbox.pack_start(&header_stack, false, false, 0);

    // Zoom controls
    let zoom_out_btn =
        gtk::Button::from_icon_name(Some("zoom-out-symbolic"), gtk::IconSize::Button);
    zoom_out_btn.set_tooltip_text(Some("Zoom Out"));
    zoom_out_btn.connect_clicked({
        let state = state.clone();
        move |_| zoom_out(&state)
    });

    let zoom_reset_btn = gtk::Button::new();
    let zoom_label = gtk::Label::new(None);
    zoom_label.set_width_chars(10);
    zoom_reset_btn.add(&zoom_label);
    zoom_reset_btn.set_tooltip_text(Some("Fit all monitors to the preview"));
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
    headerbar.set_custom_title(Some(&headerbar_title_hbox));

    // Menu button
    let menu_button = gtk::MenuButton::new();
    let menu_icon = gtk::Image::from_icon_name(Some("open-menu-symbolic"), gtk::IconSize::Button);
    menu_button.add(&menu_icon);
    let menu_popover = create_menu_popover(state, &window);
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
    let copy_message = gtk::Button::new();
    copy_message.set_relief(gtk::ReliefStyle::None);
    copy_message.set_tooltip_text(Some("Click to copy message"));
    let message_row = gtk::Box::new(Orientation::Horizontal, 10);
    let feedback = gtk::Label::new(Some("Copy"));
    message_row.pack_start(&info_label, true, true, 0);
    message_row.pack_end(&feedback, false, false, 0);
    copy_message.add(&message_row);
    copy_message.connect_clicked({
        let label = info_label.clone();
        let feedback = feedback.clone();
        move |_| {
            gtk::Clipboard::get(&gdk::SELECTION_CLIPBOARD).set_text(&label.text());
            feedback.set_text("✓ Copied");
        }
    });
    info_bar.connect_revealed_notify({
        let feedback = feedback.clone();
        move |_| feedback.set_text("Copy")
    });
    info_label.connect_label_notify(move |_| feedback.set_text("Copy"));
    info_content.pack_start(&copy_message, true, true, 0);
    // The bar opts out of window.show_all(); show its children separately.
    info_content.show_all();
    info_label.show();

    info_bar.connect_response({
        let info_bar = info_bar.clone();
        move |_, _| {
            info_bar.set_visible(false);
        }
    });

    main_box.pack_start(&info_bar, false, true, 0);

    // Paned: canvas (left) | forms (right)
    let paned = gtk::Paned::new(Orientation::Horizontal);

    // Left: Canvas in scrolled window
    let canvas_scroller =
        gtk::ScrolledWindow::new(None::<&gtk::Adjustment>, None::<&gtk::Adjustment>);
    canvas_scroller.set_policy(PolicyType::Automatic, PolicyType::Automatic);
    canvas_scroller.set_min_content_width(400);
    canvas_scroller.set_min_content_height(300);

    // DrawingArea for rendering output previews
    let draw_area = gtk::DrawingArea::new();
    draw_area.set_hexpand(true);
    draw_area.set_vexpand(true);
    draw_area.add_events(
        gtk::gdk::EventMask::BUTTON_PRESS_MASK
            | gtk::gdk::EventMask::BUTTON_RELEASE_MASK
            | gtk::gdk::EventMask::POINTER_MOTION_MASK
            | gtk::gdk::EventMask::SCROLL_MASK
            | gtk::gdk::EventMask::SMOOTH_SCROLL_MASK,
    );
    draw_area.connect_draw({
        let state = state.clone();
        move |area, cr| {
            render_drawing(area, cr, &state);
            Propagation::Proceed
        }
    });
    draw_area.connect_button_press_event({
        let state = state.clone();
        move |_area, event| {
            handle_button_press(event, &state);
            Propagation::Proceed
        }
    });
    draw_area.connect_button_release_event({
        let state = state.clone();
        move |_area, event| {
            handle_button_release(event, &state);
            Propagation::Proceed
        }
    });
    draw_area.connect_motion_notify_event({
        let state = state.clone();
        move |_area, event| {
            handle_motion(event, &state);
            Propagation::Proceed
        }
    });
    draw_area.connect_scroll_event({
        let state = state.clone();
        let remainder = std::cell::Cell::new(0.0);
        move |_area, event| handle_scroll(event, &state, &remainder)
    });

    canvas_scroller.add(&draw_area);
    canvas_scroller.connect_size_allocate({
        let state = state.clone();
        move |_, _| {
            update_ui(&state);
        }
    });

    paned.pack1(&canvas_scroller, true, true);

    // Right: Form panel with stack switcher
    let forms_box = gtk::Box::new(Orientation::Vertical, 0);
    forms_box.pack_start(&super::all_scale::control(state), false, false, 4);

    let stack = gtk::Stack::new();
    stack.set_transition_type(StackTransitionType::Crossfade);

    let switcher = gtk::StackSwitcher::new();
    switcher.set_widget_name("monitor-tabs");
    let mut tab_rules = String::new();
    for index in 0..crate::identify::PALETTE.len() {
        let [r, g, b] = crate::identify::color(index);
        tab_rules.push_str(&format!("#monitor-tabs button:nth-child({}n+{}) {{background-image:none;background-color:rgb({r},{g},{b});color:white;border-bottom:3px solid transparent;}}",crate::identify::PALETTE.len(),index+1));
    }
    tab_rules
        .push_str("#monitor-tabs button:checked {border-bottom-color:white;font-weight:bold;}");
    let tabs_css = gtk::CssProvider::new();
    tabs_css
        .load_from_data(tab_rules.as_bytes())
        .expect("valid monitor tab styles");
    if let Some(screen) = gdk::Screen::default() {
        gtk::StyleContext::add_provider_for_screen(
            &screen,
            &tabs_css,
            gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
        );
    }
    switcher.set_stack(Some(&stack));
    stack.connect_visible_child_notify({
        let canvas = draw_area.clone();
        move |_| canvas.queue_draw()
    });

    // Placeholder page
    let no_outputs = gtk::Label::new(Some(
        "No outputs connected.\n\n\
         Connect a display to configure it.",
    ));
    no_outputs.set_margin(20);
    no_outputs.set_wrap(true);
    stack.add_titled(&no_outputs, "no-outputs", "No Outputs");

    forms_box.pack_start(&switcher, false, false, 4);
    forms_box.pack_start(&stack, false, false, 8);

    let panel_scroll = gtk::ScrolledWindow::new(None::<&gtk::Adjustment>, None::<&gtk::Adjustment>);
    panel_scroll.set_policy(PolicyType::Automatic, PolicyType::Automatic);
    panel_scroll.set_min_content_width(400);
    panel_scroll.add(&forms_box);
    paned.pack2(&panel_scroll, false, false);

    main_box.pack_start(&paned, true, true, 0);

    window.add(&main_box);

    // Connect delete event
    let close_state = state.clone();
    window.connect_delete_event(move |_, _| {
        if close_state.lock().unwrap().rollback.is_some()
            && !update::finish_trial(&close_state, false)
        {
            return Propagation::Stop;
        }
        tracing::info!("wdisplays closing");
        Propagation::Proceed
    });

    // Store widgets in state
    {
        let mut s = state.lock().unwrap();
        s.header_stack = Some(header_stack);
        s.countdown = Some(countdown);
        s.trial_buttons = Some((keep_label, restore_label));
        s.editor = Some(paned);
        s.stack = Some(stack);
        s.scroller = Some(canvas_scroller);
        s.info_bar = Some(info_bar);
        s.info_label = Some(info_label);
        s.zoom_out = Some(zoom_out_btn);
        s.zoom_label = Some(zoom_label);
        update::update_zoom_label(&s);
        s.zoom_in = Some(zoom_in_btn);
        s.menu_button = Some(menu_button);
        s.canvas = Some(draw_area.upcast());
        s.spinner = Some(spinner);
    }

    tracing::debug!("Window setup complete");
    window
}

// === Zoom controls ===

fn zoom_out(state: &Arc<std::sync::Mutex<WdState>>) {
    let mut s = state.lock().unwrap();
    s.auto_fit = false;
    s.zoom = (s.zoom * 0.8).max(0.001);
    tracing::debug!("Zoom out: {:.0}%", s.zoom * 100.0);
    drop(s);
    update_ui(state);
}

fn zoom_in(state: &Arc<std::sync::Mutex<WdState>>) {
    let mut s = state.lock().unwrap();
    s.auto_fit = false;
    s.zoom = (s.zoom * 1.25).min(10.0);
    tracing::debug!("Zoom in: {:.0}%", s.zoom * 100.0);
    drop(s);
    update_ui(state);
}

fn zoom_reset(state: &Arc<std::sync::Mutex<WdState>>) {
    let mut s = state.lock().unwrap();
    s.auto_fit = true;
    drop(s);
    update_ui(state);
}

// === Menu ===

fn create_menu_popover(
    state: &Arc<std::sync::Mutex<WdState>>,
    window: &gtk::Window,
) -> gtk::Popover {
    let menu_box = gtk::Box::new(Orientation::Vertical, 6);
    menu_box.set_margin_start(10);
    menu_box.set_margin_end(10);
    menu_box.set_margin_top(10);
    menu_box.set_margin_bottom(10);

    let capture_btn = gtk::CheckButton::with_label("Show Screen Contents");
    capture_btn.set_sensitive(matches!(
        state.lock().unwrap().output_backend,
        crate::state::OutputBackend::Wayland
    ));
    capture_btn.connect_toggled({
        let state = state.clone();
        let owner = window.downgrade();
        move |btn| {
            super::capture::toggle(&state, btn, owner.upgrade().is_some_and(|w| w.is_active()));
        }
    });
    menu_box.pack_start(&capture_btn, true, true, 0);
    window.connect_is_active_notify({
        let state = state.clone();
        let btn = capture_btn.clone();
        move |w| super::capture::toggle(&state, &btn, w.is_active())
    });
    capture_btn.set_active(capture_btn.is_sensitive());
    let immediate = gtk::CheckButton::with_label("Apply immediately");
    immediate.set_tooltip_text(Some(
        "Apply one second after the last edit. Keep or restore the layout as usual.",
    ));
    immediate.set_sensitive(!matches!(
        state.lock().unwrap().output_backend,
        crate::state::OutputBackend::ReadOnly
    ));
    immediate.connect_toggled({
        let state = state.clone();
        move |b| {
            state.lock().unwrap().autoapply = b.is_active();
            update::schedule_apply(&state);
        }
    });
    menu_box.pack_start(&immediate, true, true, 0);

    let overlay_btn = gtk::Button::with_label("Identify monitors");
    let owner = window.downgrade();
    let identify_state = state.clone();
    overlay_btn.connect_clicked(move |_| {
        if let Some(window) = owner.upgrade() {
            crate::identify::show(&window, &identify_state);
        }
    });
    menu_box.pack_start(&overlay_btn, true, true, 0);

    let popover = gtk::Popover::new(None::<&gtk::Widget>);
    popover.add(&menu_box);
    menu_box.show_all();
    popover
}

// === Canvas Drawing ===

fn render_drawing(
    _area: &gtk::DrawingArea,
    cr: &gdk::cairo::Context,
    state: &Arc<std::sync::Mutex<WdState>>,
) {
    let _s = state.lock().unwrap();

    // Background
    let bg = &_s.render.bg_color;
    cr.set_source_rgba(bg[0] as f64, bg[1] as f64, bg[2] as f64, bg[3] as f64);
    let _ = cr.paint();

    // Draw each head's preview rectangle
    for head in &_s.render.heads {
        draw_head_rect(cr, head, &_s.render);
        if let Some(output) = _s.heads.get(head.head_index) {
            let _ = cr.save();
            let (x, y) = (head.x1 as f64, head.y1 as f64);
            cr.rectangle(
                x + 3.,
                y + 3.,
                (head.x2 - head.x1) as f64 - 6.,
                (head.y2 - head.y1) as f64 - 6.,
            );
            cr.clip();
            if let Some(image) = _s.thumbnails.get(&output.name) {
                let _ = cr.save();
                cr.translate(x, y);
                // The thumbnail is already in live desktop orientation. Mirror
                // only the pending difference, leaving tile annotations readable.
                use crate::state::WlOutputTransform as T;
                let live_flipped = matches!(
                    output.transform,
                    T::Flipped | T::FlippedRotate90 | T::FlippedRotate180 | T::FlippedRotate270
                );
                if head.queued.x_invert != live_flipped {
                    cr.translate(f64::from(head.x2 - head.x1), 0.);
                    cr.scale(-1., 1.);
                }
                cr.scale(
                    f64::from(head.x2 - head.x1) / f64::from(image.width()),
                    f64::from(head.y2 - head.y1) / f64::from(image.height()),
                );
                cr.set_source_pixbuf(image, 0., 0.);
                let _ = cr.paint();
                cr.set_source_rgba(0., 0., 0., 0.4);
                let _ = cr.paint();
                let _ = cr.restore();
            }
            cr.set_source_rgb(1., 1., 1.);
            let (w, h) = (f64::from(head.x2 - head.x1), f64::from(head.y2 - head.y1));
            let rot = usize::from(head.queued.rotation) % 4;
            // Map the physical panel's down vector back into layout coordinates.
            // In Cairo's y-down space, 270° sends (0, 1) to the right.
            let (mut dx, dy) = [(0., 1.), (-1., 0.), (0., -1.), (1., 0.)][rot];
            if head.queued.x_invert {
                dx = -dx;
            }
            // Triple the original 11px radius, shrinking only to stay inside small tiles.
            let (cx, cy) = (x + w * (0.5 + 0.3 * dx), y + h * (0.5 + 0.3 * dy));
            let r = ((cx - x).min(x + w - cx).min(cy - y).min(y + h - cy) - 3.).clamp(0., 33.);
            cr.arc(cx, cy, r, 0., std::f64::consts::TAU);
            cr.set_source_rgba(0., 0., 0., 0.38);
            let _ = cr.fill();
            let _ = cr.save();
            cr.translate(cx, cy);
            cr.rotate((-dx).atan2(dy));
            cr.set_source_rgb(1., 1., 1.);
            cr.set_line_width((r * 0.19).max(1.));
            cr.move_to(0., -r * 0.58);
            cr.line_to(0., r * 0.48);
            cr.move_to(-r * 0.40, r * 0.10);
            cr.line_to(0., r * 0.54);
            cr.line_to(r * 0.40, r * 0.10);
            let _ = cr.stroke();
            let _ = cr.restore();
            cr.set_source_rgb(1., 1., 1.);
            cr.set_font_size(30.);
            let line_width = |baseline: f64, ascent: f64| {
                if baseline + 6. >= cy - r && baseline - ascent <= cy + r {
                    cx - r - x - 13.
                } else {
                    w - 18.
                }
            };
            tile_line(cr, &output.name, x + 9., y + 35., line_width(y + 35., 30.));
            if let Some(f) = _s
                .head_forms
                .as_ref()
                .and_then(|fs| fs.get(head.head_index))
            {
                cr.set_font_size(12.);
                let rows = [
                    format!(
                        "{}×{} · {:.2} Hz",
                        f.width.value_as_int(),
                        f.height.value_as_int(),
                        f.refresh.value()
                    ),
                    format!(
                        "Scale {:.2}× · {}°{}",
                        f.scale.value(),
                        rot * 90,
                        if f.flipped.is_active() {
                            " · flipped"
                        } else {
                            ""
                        }
                    ),
                    format!(
                        "Position {}, {}",
                        f.pos_x.value_as_int(),
                        f.pos_y.value_as_int()
                    ),
                    output.description.clone().unwrap_or_default(),
                    format!("{} × {} mm", output.physical_width, output.physical_height),
                ];
                for (i, line) in rows.iter().enumerate() {
                    let baseline = 55. + i as f64 * 16.;
                    if baseline + 5. > h {
                        break;
                    }
                    let [red, green, blue] = [
                        [0.76, 0.95, 1.],
                        [1., 0.88, 0.62],
                        [0.84, 1., 0.76],
                        [0.97, 0.84, 1.],
                        [0.86, 0.89, 0.94],
                    ][i];
                    cr.set_source_rgb(red, green, blue);
                    tile_line(
                        cr,
                        line,
                        x + 9.,
                        y + baseline,
                        line_width(y + baseline, 14.),
                    );
                }
            }
            let _ = cr.restore();
        }
    }
    // Draw selection last, so adjoining or overlapping tiles can't hide the outline.
    if let Some(selected) = _s
        .stack
        .as_ref()
        .and_then(|s| s.visible_child_name())
        .and_then(|name| name.parse::<usize>().ok())
        .and_then(|i| _s.render.heads.iter().find(|h| h.head_index == i))
    {
        let w = f64::from(selected.x2 - selected.x1);
        let h = f64::from(selected.y2 - selected.y1);
        let line = 4.0_f64.min(w / 2.).min(h / 2.);
        if line > 0. {
            cr.set_source_rgb(1., 1., 1.);
            cr.set_line_width(line);
            cr.rectangle(
                f64::from(selected.x1) + line / 2.,
                f64::from(selected.y1) + line / 2.,
                w - line,
                h - line,
            );
            let _ = cr.stroke();
        }
    }
}

/// Keep annotations inside their own tile, even for long EDID descriptions.
fn tile_line(cr: &gdk::cairo::Context, text: &str, x: f64, y: f64, width: f64) {
    let fits = |s: &str| cr.text_extents(s).is_ok_and(|e| e.x_advance() <= width);
    if !fits("…") {
        return;
    }
    cr.move_to(x, y);
    if fits(text) {
        let _ = cr.show_text(text);
        return;
    }
    let mut short = String::new();
    for ch in text.chars() {
        short.push(ch);
        if !fits(&format!("{short}…")) {
            short.pop();
            break;
        }
    }
    short.push('…');
    let _ = cr.show_text(&short);
}

fn draw_head_rect(
    cr: &gdk::cairo::Context,
    render: &crate::state::WdRenderHeadData,
    render_data: &crate::state::WdRenderData,
) {
    let [r, g, b] = crate::identify::color(render.head_index).map(|c| f64::from(c) / 255.);
    let border = &render_data.border_color;

    let x1 = render.x1 as f64;
    let y1 = render.y1 as f64;
    let x2 = render.x2 as f64;
    let y2 = render.y2 as f64;
    let w = x2 - x1;
    let h = y2 - y1;

    // Fill rectangle
    cr.set_source_rgb(r, g, b);
    cr.rectangle(x1, y1, w, h);
    let _ = cr.fill();

    // Border
    cr.set_source_rgba(
        border[0] as f64,
        border[1] as f64,
        border[2] as f64,
        border[3] as f64,
    );
    cr.set_line_width(2.0);
    cr.rectangle(x1, y1, w, h);
    let _ = cr.stroke();
}

// === Header apply/cancel state ===

fn cancel_changes(state: &Arc<std::sync::Mutex<WdState>>) {
    update::hide_error(state);
    update::ui_reset_heads(state);
}

fn update_ui(state: &Arc<std::sync::Mutex<WdState>>) {
    update::update_ui(state);
}

// === Mouse Interaction ===

const SNAP_GRID: i32 = 50;

fn snap_to_grid(value: i32) -> i32 {
    (value / SNAP_GRID) * SNAP_GRID
}

/// Canvas-space hit test against render head rectangles.
/// Returns the index of the clicked head, or None.
fn hit_test_head(
    canvas_x: f64,
    canvas_y: f64,
    state: &Arc<std::sync::Mutex<WdState>>,
) -> Option<usize> {
    let s = state.lock().unwrap();
    let heads = &s.render.heads;
    for (i, head) in heads.iter().enumerate().rev() {
        if canvas_x >= head.x1 as f64
            && canvas_x <= head.x2 as f64
            && canvas_y >= head.y1 as f64
            && canvas_y <= head.y2 as f64
        {
            return Some(i);
        }
    }
    None
}

/// Convert canvas-space point to world-space position.
fn canvas_to_world(
    canvas_x: f64,
    canvas_y: f64,
    state: &Arc<std::sync::Mutex<WdState>>,
) -> (f64, f64) {
    let s = state.lock().unwrap();
    let zoom = s.zoom.max(0.001);
    let scroll_x = s.render.scroll_x as f64;
    let scroll_y = s.render.scroll_y as f64;
    let x_origin = s.render.x_origin as f64;
    let y_origin = s.render.y_origin as f64;
    (
        (canvas_x + scroll_x + x_origin) / zoom,
        (canvas_y + scroll_y + y_origin) / zoom,
    )
}

fn handle_button_press(event: &gdk::EventButton, state: &Arc<std::sync::Mutex<WdState>>) {
    let (x, y) = event.position();
    let button = event.button();

    tracing::debug!("button press at ({}, {}) button={}", x, y, button);

    // Left-click: hit-test heads for drag
    if button == 1 {
        let idx = hit_test_head(x, y, state);
        if let Some(render_idx) = idx {
            let s = state.lock().unwrap();
            let head_count = s.render.heads.len();
            let form_count = match &s.head_forms {
                Some(f) => f.len(),
                None => 0,
            };

            if render_idx < head_count && render_idx < form_count {
                let head = &s.render.heads[render_idx];
                // Click offset within the head's canvas-space rect
                let click_x = x - head.x1 as f64;
                let click_y = y - head.y1 as f64;

                // Store render index + click offset
                let index = head.head_index;
                let stack = s.stack.clone();
                drop(s);
                if let Some(stack) = stack {
                    stack.set_visible_child_name(&index.to_string());
                }
                let mut s = state.lock().unwrap();
                s.dragging = Some((
                    index,
                    WdPoint {
                        x: click_x,
                        y: click_y,
                    },
                ));
                return;
            }
        }
    }

    // Middle-click or right-click: start panning
    if button == 2 || button == 3 {
        let mut s = state.lock().unwrap();
        s.panning = true;
        s.pan_last = WdPoint { x, y };
    }
}

fn handle_button_release(_event: &gdk::EventButton, state: &Arc<std::sync::Mutex<WdState>>) {
    let mut s = state.lock().unwrap();
    s.panning = false;
    let dragged = s.dragging.take().is_some();
    drop(s);
    update_ui(state);
    if dragged {
        update::schedule_apply(state);
    }
}

fn handle_motion(
    event: &gdk::EventMotion,
    state: &Arc<std::sync::Mutex<WdState>>,
) -> glib::Propagation {
    let (x, y) = event.position();

    // Drag mode: reposition a head
    {
        let mut s = state.lock().unwrap();
        if s.panning {
            s.auto_fit = false;
            s.view_center.x -= (x - s.pan_last.x) / s.zoom;
            s.view_center.y -= (y - s.pan_last.y) / s.zoom;
            s.pan_last = WdPoint { x, y };
            drop(s);
            update_ui(state);
            return glib::Propagation::Stop;
        }
    }
    {
        let (render_idx, click_offset) = {
            let s = state.lock().unwrap();
            match s.dragging {
                Some((ri, co)) => (ri, co),
                None => return glib::Propagation::Proceed,
            }
        };

        // Read form data for this head
        let (head_w, head_h, head_scale) = {
            let s = state.lock().unwrap();
            let form = match s
                .head_forms
                .as_ref()
                .and_then(|forms| forms.get(render_idx))
            {
                Some(f) => f,
                None => return glib::Propagation::Proceed,
            };
            (
                form.width.value() as i32,
                form.height.value() as i32,
                form.scale.value(),
            )
        };

        if head_scale <= 0.0 || head_w <= 0 || head_h <= 0 {
            return glib::Propagation::Proceed;
        }

        // New world position = canvas-to-world(canvas_x - click_offset)
        let new_world = canvas_to_world(x - click_offset.x, y - click_offset.y, state);
        let snap_x = snap_to_grid(new_world.0 as i32);
        let snap_y = snap_to_grid(new_world.1 as i32);

        // Update form values
        {
            let mut s = state.lock().unwrap();
            let form = match s
                .head_forms
                .as_mut()
                .and_then(|forms| forms.get_mut(render_idx))
            {
                Some(f) => f,
                None => return glib::Propagation::Proceed,
            };
            let (px, py) = (form.pos_x.clone(), form.pos_y.clone());
            drop(s);
            px.set_value(snap_x as f64);
            py.set_value(snap_y as f64);
        }

        update::update_canvas_size(state);
        update::queue_canvas_draw(state);
    }

    glib::Propagation::Proceed
}

fn handle_scroll(
    event: &gdk::EventScroll,
    state: &Arc<std::sync::Mutex<WdState>>,
    remainder: &std::cell::Cell<f64>,
) -> Propagation {
    let rotate = event.state().contains(gdk::ModifierType::SHIFT_MASK);
    let steps = match event.direction() {
        gdk::ScrollDirection::Up => 1.0,
        gdk::ScrollDirection::Down => -1.0,
        gdk::ScrollDirection::Left if rotate => 1.0,
        gdk::ScrollDirection::Right if rotate => -1.0,
        gdk::ScrollDirection::Smooth => {
            let (x, y) = event.delta();
            if rotate && x.abs() > y.abs() { -x } else { -y }
        }
        _ => return Propagation::Proceed,
    };
    if rotate {
        let total = if event.direction() == gdk::ScrollDirection::Smooth {
            remainder.get() + steps
        } else {
            steps
        };
        remainder.set(total.fract());
        let ticks = total.trunc() as i32;
        if ticks != 0 {
            let controls = {
                let s = state.lock().unwrap();
                s.stack
                    .as_ref()
                    .and_then(|stack| stack.visible_child_name())
                    .and_then(|page| page.parse::<usize>().ok())
                    .and_then(|i| s.head_forms.as_ref()?.get(i))
                    .filter(|f| f.enabled.is_active())
                    .map(|f| {
                        let next =
                            (f.rotation_index() as i32 + ticks.signum()).rem_euclid(4) as usize;
                        f.rotations[next].clone()
                    })
            };
            if let Some(button) = controls {
                button.set_active(true);
            }
        }
        return Propagation::Stop;
    }
    remainder.set(0.);
    if steps != 0.0 {
        let mut s = state.lock().unwrap();
        s.auto_fit = false;
        s.zoom = (s.zoom * 1.25_f64.powf(steps)).clamp(0.001, 10.0);
        drop(s);
        update_ui(state);
    }
    Propagation::Stop
}
