//! UI update logic for wdisplays.
//!
//! Functions for updating the UI when outputs change,
//! checking for pending changes, and applying/canceling configuration changes.

use gtk::prelude::*;
use std::sync::Arc;
use tracing;

use crate::state::{WdState, WlOutputTransform};
use crate::ui::head_form::HeadForm;

/// All head fields mask.
pub const WD_FIELDS_ALL: u32 = (1 << 8) - 1;
pub const WD_FIELD_NAME: u32 = 1 << 0;
pub const WD_FIELD_ENABLED: u32 = 1 << 1;
pub const WD_FIELD_DESCRIPTION: u32 = 1 << 2;
pub const WD_FIELD_PHYSICAL_SIZE: u32 = 1 << 3;
pub const WD_FIELD_SCALE: u32 = 1 << 4;
pub const WD_FIELD_POSITION: u32 = 1 << 5;
pub const WD_FIELD_MODE: u32 = 1 << 6;
pub const WD_FIELD_TRANSFORM: u32 = 1 << 7;

/// Canvas margin in logical pixels.
const CANVAS_MARGIN: i32 = 40;

fn layout_differences(
    old: &[crate::state::WdHead],
    live: &[crate::state::WdHead],
) -> Vec<&'static str> {
    let mut fields = Vec::new();
    let mut add = |name| {
        if !fields.contains(&name) {
            fields.push(name);
        }
    };
    if old.len() != live.len() {
        add("connections");
    }
    for h in live {
        let Some(p) = old.iter().find(|p| p.name == h.name) else {
            add("connections");
            continue;
        };
        if h.enabled != p.enabled {
            add("enabled monitors");
            continue;
        }
        if !h.enabled {
            continue;
        }
        if h.scale != p.scale {
            add("scale");
        }
        if (h.x, h.y) != (p.x, p.y) {
            add("position");
        }
        if h.transform != p.transform {
            add("orientation");
        }
        let mode = |h: &crate::state::WdHead| {
            h.mode
                .as_ref()
                .map(|m| (m.width, m.height, m.refresh))
                .unwrap_or((
                    h.custom_mode.width,
                    h.custom_mode.height,
                    h.custom_mode.refresh,
                ))
        };
        if mode(h) != mode(p) {
            add("display mode");
        }
    }
    fields
}

pub fn sync_live(state: &Arc<std::sync::Mutex<WdState>>, mut live: Vec<crate::state::WdHead>) {
    let mut s = state.lock().unwrap();
    // Keep connector indices stable for the current form widgets.
    live.sort_by_key(|h| {
        s.heads
            .iter()
            .position(|old| old.name == h.name)
            .unwrap_or(usize::MAX)
    });
    let same_connectors =
        live.len() == s.heads.len() && live.iter().zip(&s.heads).all(|(a, b)| a.name == b.name);
    let keep_edits = s.head_forms.is_some()
        && s.rollback.is_none()
        && same_connectors
        && has_changes_unlocked(&s);
    let selected = s
        .stack
        .as_ref()
        .and_then(|stack| stack.visible_child_name())
        .and_then(|i| i.parse::<usize>().ok())
        .and_then(|i| s.heads.get(i))
        .map(|h| h.name.clone());
    s.heads = live;
    let restored = s
        .rollback
        .as_ref()
        .is_some_and(|old| layout_differences(old, &s.heads).is_empty());
    if restored {
        s.rollback = None;
        if let Some(editor) = &s.editor {
            editor.set_sensitive(true);
        }
    }
    if s.head_forms.is_none() {
        return;
    }
    let page = selected.and_then(|name| s.heads.iter().position(|h| h.name == name));
    let stack = s.stack.clone();
    drop(s);
    if keep_edits {
        update_ui(state);
    } else {
        ui_reset_heads(state);
        if let (Some(stack), Some(page)) = (stack, page) {
            stack.set_visible_child_name(&page.to_string());
        }
    }
    if restored {
        show_message(state, gtk::MessageType::Info, "Previous layout restored");
    }
}

pub fn update_ui(state: &Arc<std::sync::Mutex<WdState>>) {
    if state.lock().unwrap().adjusting_global {
        return;
    }
    show_apply(state);
    update_canvas_size(state);
    queue_canvas_draw(state);
}

/// Shows the apply button if there are changes, or the title if not.
pub fn show_apply(state: &Arc<std::sync::Mutex<WdState>>) {
    let has = has_changes(state);
    let s = state.lock().unwrap();
    if let (Some(old), Some((keep, restore))) = (&s.rollback, &s.trial_buttons) {
        let changes: Vec<_> = s
            .heads
            .iter()
            .filter(|h| h.enabled)
            .filter_map(|h| {
                let prev = old.iter().find(|p| p.enabled && p.name == h.name)?;
                (prev.scale != h.scale).then_some((h.name.as_str(), prev.scale, h.scale))
            })
            .collect();
        let details = changes
            .iter()
            .map(|(name, prev, now)| format!("{name}: {prev:.2}× → {now:.2}×"))
            .collect::<Vec<_>>()
            .join("\n");
        if let Some(&(_, prev, now)) = changes.first()
            && changes.iter().all(|&(_, a, b)| a == prev && b == now)
        {
            keep.set_label(&format!("Keep {now:.2}×"));
            restore.set_label(&format!("Restore {prev:.2}×"));
        } else if changes.is_empty() && layout_differences(old, &s.heads).len() == 1 {
            let field = layout_differences(old, &s.heads)[0];
            keep.set_label(&format!("Keep {field}"));
            restore.set_label(&format!("Restore {field}"));
        } else {
            keep.set_label("Keep current layout");
            restore.set_label("Restore previous layout");
        }
        keep.set_tooltip_text(Some(
            format!("Keep the settings currently on screen.\n{details}").trim_end(),
        ));
        restore.set_tooltip_text(Some(
            format!("Return to the settings used before Apply.\n{details}").trim_end(),
        ));
    }
    if let Some(stack) = &s.header_stack {
        stack.set_visible_child_name(if s.rollback.is_some() {
            "trial"
        } else if has {
            "apply"
        } else {
            "title"
        });
    }
}

/// Applies the current configuration to the compositor.
pub fn apply_state(state: &Arc<std::sync::Mutex<WdState>>) {
    use crate::state::{OutputBackend, WdCustomMode};
    let (backend, before, desired) = {
        let s = state.lock().unwrap();
        if s.rollback.is_some() {
            return;
        }
        let Some(forms) = &s.head_forms else { return };
        let mut desired = s.heads.clone();
        for f in forms {
            let h = &mut desired[f.head_index];
            h.enabled = f.enabled.is_active();
            if !h.enabled {
                continue;
            }
            h.x = f.pos_x.value_as_int();
            h.y = f.pos_y.value_as_int();
            h.scale = f.scale.value();
            h.transform = f.transform_from_form();
            let (width, height, refresh) = (
                f.width.value_as_int(),
                f.height.value_as_int(),
                (f.refresh.value() * 1000.).round() as i32,
            );
            h.mode = h
                .modes
                .iter()
                .find(|m| (m.width, m.height, m.refresh) == (width, height, refresh))
                .cloned();
            h.custom_mode = WdCustomMode {
                width,
                height,
                refresh,
            };
        }
        (s.output_backend, s.heads.clone(), desired)
    };
    let result = match backend {
        OutputBackend::Wayland => crate::compositor::apply(&before, &desired)
            .map(|old| (old, crate::compositor::snapshot().unwrap_or(desired))),
        OutputBackend::Demo => Ok((before, desired)),
        OutputBackend::ReadOnly => Err(anyhow::anyhow!(
            "Applying changes requires a compositor with wlr-output-management support"
        )),
    };
    match result {
        Ok((old, heads)) => {
            let mut s = state.lock().unwrap();
            s.heads = heads;
            s.rollback = Some(old);
            s.trial_id += 1;
            let id = s.trial_id;
            s.countdown.as_ref().unwrap().set_text("Reverting in 15s");
            s.editor.as_ref().unwrap().set_sensitive(false);
            drop(s);
            let deadline = std::time::Instant::now() + std::time::Duration::from_secs(15);
            let timer_state = state.clone();
            glib::timeout_add_local(std::time::Duration::from_millis(200), move || {
                let s = timer_state.lock().unwrap();
                if s.trial_id != id || s.rollback.is_none() {
                    return glib::ControlFlow::Break;
                }
                let remaining = deadline
                    .saturating_duration_since(std::time::Instant::now())
                    .as_secs_f64()
                    .ceil() as u32;
                if remaining == 0 {
                    drop(s);
                    finish_trial(&timer_state, false);
                    return glib::ControlFlow::Break;
                }
                s.countdown
                    .as_ref()
                    .unwrap()
                    .set_text(&format!("Reverting in {remaining}s"));
                glib::ControlFlow::Continue
            });
            hide_error(state);
            ui_reset_heads(state);
        }
        Err(e) => {
            tracing::warn!("{e:#}");
            show_error(state, &format!("{e:#}"));
        }
    }
}

pub fn finish_trial(state: &Arc<std::sync::Mutex<WdState>>, keep: bool) -> bool {
    use crate::state::OutputBackend;
    let (old, backend) = {
        let s = state.lock().unwrap();
        let Some(old) = s.rollback.clone() else {
            return true;
        };
        (old, s.output_backend)
    };
    let restored = if keep {
        None
    } else if matches!(backend, OutputBackend::Wayland) {
        let result = crate::compositor::snapshot().and_then(|live| {
            let targets = live
                .iter()
                .map(|h| old.iter().find(|o| o.name == h.name).unwrap_or(h).clone())
                .collect::<Vec<_>>();
            crate::compositor::apply(&live, &targets)?;
            Ok(crate::compositor::snapshot().unwrap_or(targets))
        });
        match result {
            Ok(h) => Some(h),
            Err(e) => {
                show_error(
                    state,
                    &format!(
                        "Could not restore the previous layout: {e:#}. Retry Revert or choose Keep."
                    ),
                );
                state
                    .lock()
                    .unwrap()
                    .countdown
                    .as_ref()
                    .unwrap()
                    .set_text("Restore failed");
                return false;
            }
        }
    } else {
        Some(old)
    };
    let mut s = state.lock().unwrap();
    s.rollback = None;
    if let Some(h) = restored {
        s.heads = h;
    }
    s.editor.as_ref().unwrap().set_sensitive(true);
    drop(s);
    hide_error(state);
    ui_reset_heads(state);
    true
}

/// Recalculates the canvas size from all enabled heads.
pub fn update_canvas_size(state: &Arc<std::sync::Mutex<WdState>>) {
    // Read form values first (immutable borrow)
    let form_data: Vec<(bool, f64, f64, f64, f64, f64, usize)> = {
        let s = state.lock().unwrap();
        let forms = match &s.head_forms {
            Some(f) => f,
            None => return,
        };
        forms
            .iter()
            .map(|f| {
                (
                    f.enabled.is_active(),
                    f.scale.value(),
                    f.pos_x.value(),
                    f.pos_y.value(),
                    f.width.value(),
                    f.height.value(),
                    f.rotation_index(),
                )
            })
            .collect()
    };

    // Now mutate state
    let mut s = state.lock().unwrap();
    let (mut x_min, mut y_min) = (i32::MAX, i32::MAX);
    let (mut x_max, mut y_max) = (i32::MIN, i32::MIN);

    for (enabled, scale, x_f, y_f, w_f, h_f, rot) in &form_data {
        if !enabled {
            continue;
        }
        let x = *x_f as i32;
        let y = *y_f as i32;
        let mut w = *w_f as i32;
        let mut h = *h_f as i32;
        if *scale <= 0.0 {
            continue;
        }
        if *rot == 1 || *rot == 3 {
            std::mem::swap(&mut w, &mut h);
        }
        let x2 = x + (w as f64 / scale) as i32;
        let y2 = y + (h as f64 / scale) as i32;
        x_min = x_min.min(x);
        x_max = x_max.max(x2);
        y_min = y_min.min(y);
        y_max = y_max.max(y2);
    }

    if x_min > x_max {
        (x_min, y_min, x_max, y_max) = (0, 0, 1, 1);
    }
    let (w, h) = ((x_max - x_min).max(1) as f64, (y_max - y_min).max(1) as f64);
    if s.dragging.is_none()
        && let Some(sw) = &s.scroller
    {
        let (vw, vh) = (sw.allocated_width() as f64, sw.allocated_height() as f64);
        const MARGIN_FRACTION: f64 = 0.20;
        if vw > 1. && vh > 1. {
            if s.auto_fit {
                s.zoom = (vw / w).min(vh / h) * (1. - 2. * MARGIN_FRACTION);
                s.view_center.x = x_min as f64 + w / 2.;
                s.view_center.y = y_min as f64 + h / 2.;
            }
            s.render.x_origin = (s.view_center.x * s.zoom - vw / 2.).round() as i32;
            s.render.y_origin = (s.view_center.y * s.zoom - vh / 2.).round() as i32;
        }
    }
    s.render.width = ((x_max - x_min) as f64 * s.zoom).ceil() as i32 + CANVAS_MARGIN * 2;
    s.render.height = ((y_max - y_min) as f64 * s.zoom).ceil() as i32 + CANVAS_MARGIN * 2;

    if let Some(canvas) = &s.canvas {
        canvas.set_size_request(1, 1);
    }
    update_zoom_label(&s);
}

/// Updates scroll adjustment sizes.
fn update_scroll_size(s: &mut WdState) {
    let scroller = match &s.scroller {
        Some(sw) => sw.clone(),
        None => return,
    };

    let h_adj = scroller.hadjustment();
    let v_adj = scroller.vadjustment();

    let viewport_width = scroller.allocated_width();
    let viewport_height = scroller.allocated_height();
    s.render.viewport_width = viewport_width.max(1) as usize;
    s.render.viewport_height = viewport_height.max(1) as usize;

    let scroll_x_upper = s.render.width.max(0);
    let scroll_y_upper = s.render.height.max(0);

    h_adj.set_upper(scroll_x_upper as f64);
    v_adj.set_upper(scroll_y_upper as f64);
    h_adj.set_page_size(viewport_width as f64);
    v_adj.set_page_size(viewport_height as f64);
    h_adj.set_page_increment(viewport_width as f64);
    v_adj.set_page_increment(viewport_height as f64);
    h_adj.set_step_increment(viewport_width as f64 / 10.0);
    v_adj.set_step_increment(viewport_height as f64 / 10.0);

    let x = h_adj.value().min(scroll_x_upper as f64);
    let y = v_adj.value().min(scroll_y_upper as f64);
    h_adj.set_value(x);
    v_adj.set_value(y);

    s.render.scroll_x = x as i32;
    s.render.scroll_y = y as i32;
}

/// Updates the zoom reset button label.
pub fn update_zoom_label(s: &WdState) {
    if let Some(label) = &s.zoom_label {
        let prefix = if s.auto_fit { "Fit · " } else { "" };
        let text = format!("{prefix}{:.0}%", s.zoom * 100.0);
        if label.text().as_str() != text {
            label.set_text(&text);
        }
    }
}

/// Checks if any form values differ from the current head state.
pub fn has_changes(state: &Arc<std::sync::Mutex<WdState>>) -> bool {
    let s = state.lock().unwrap();
    has_changes_unlocked(&s)
}

fn has_changes_unlocked(s: &WdState) -> bool {
    let head_forms = match &s.head_forms {
        Some(forms) => forms,
        None => return false,
    };

    for form in head_forms {
        let head_idx = form.head_index;
        let head = match s.heads.get(head_idx) {
            Some(h) => h,
            None => continue,
        };

        if form.enabled.is_active() != head.enabled {
            return true;
        }
        if !head.enabled {
            continue;
        }

        let old_scale = (head.scale * 100.0).round() / 100.0;
        let new_scale = (form.scale.value() * 100.0).round() / 100.0;
        if (old_scale - new_scale).abs() > f64::EPSILON {
            return true;
        }

        if form.pos_x.value() as i32 != head.x {
            return true;
        }
        if form.pos_y.value() as i32 != head.y {
            return true;
        }

        let w = head
            .mode
            .as_ref()
            .map_or(head.custom_mode.width, |m| m.width);
        if form.width.value() as i32 != w {
            return true;
        }

        let h = head
            .mode
            .as_ref()
            .map_or(head.custom_mode.height, |m| m.height);
        if form.height.value() as i32 != h {
            return true;
        }

        let r = head
            .mode
            .as_ref()
            .map_or(head.custom_mode.refresh, |m| m.refresh);
        if (form.refresh.value() - r as f64 / 1000.0).abs() > 0.001 {
            return true;
        }

        let rot_idx = form.rotation_index();
        if rot_idx != get_rotate_index(head.transform) {
            return true;
        }

        let flipped = form.flipped.is_active();
        let head_flipped = matches!(
            head.transform,
            WlOutputTransform::Flipped
                | WlOutputTransform::FlippedRotate90
                | WlOutputTransform::FlippedRotate180
                | WlOutputTransform::FlippedRotate270
        );
        if flipped != head_flipped {
            return true;
        }
    }
    false
}

/// Gets the rotation index from a transform.
pub fn get_rotate_index(transform: WlOutputTransform) -> usize {
    match transform {
        WlOutputTransform::Rotate90 | WlOutputTransform::FlippedRotate90 => 1,
        WlOutputTransform::Rotate180 | WlOutputTransform::FlippedRotate180 => 2,
        WlOutputTransform::Rotate270 | WlOutputTransform::FlippedRotate270 => 3,
        _ => 0,
    }
}

/// Updates the UI stack to reflect current heads.
///
/// Creates new form widgets for new heads, updates existing ones,
/// and removes forms for heads that no longer exist.
pub fn ui_reset_heads(state: &Arc<std::sync::Mutex<WdState>>) {
    tracing::debug!("ui_reset_heads: acquiring lock");
    let (stack, heads) = {
        let mut s = state.lock().unwrap();
        tracing::debug!(
            "ui_reset_heads: lock acquired, stack={:?}, heads={}",
            s.stack.is_some(),
            s.heads.len()
        );
        let stack = match &s.stack {
            Some(s) => s.clone(),
            None => return,
        };
        s.head_forms = None; // Ignore callbacks during reconstruction.
        (stack, s.heads.clone())
    };
    tracing::debug!("ui_reset_heads: released lock, got {} heads", heads.len());

    // Remove placeholder if it exists
    if let Some(child) = stack.child_by_name("no-outputs") {
        stack.remove(&child);
    }

    // Remove all existing pages
    let children: Vec<gtk::Widget> = stack.children();
    for child in children {
        stack.remove(&child);
    }

    // Create new forms for each head
    let mut new_forms = Vec::new();
    for (i, head) in heads.iter().enumerate() {
        tracing::debug!("Creating form for head {}", i);
        let form = HeadForm::new(i, state);
        tracing::debug!("Updating form {} from head", i);
        form.update_from_head(head, WD_FIELDS_ALL);
        tracing::debug!("Showing form {}", i);
        form.form.show_all();
        tracing::debug!("Adding form {} to stack", i);

        let page_name = format!("{}", i);
        stack.add_titled(&form.form, &page_name, &head.name);

        new_forms.push(form);
    }

    tracing::debug!("All {} forms created and added to stack", new_forms.len());

    // If no heads, show placeholder
    if heads.is_empty() {
        let no_outputs = gtk::Label::new(Some(
            "No outputs connected.\n\nConnect a display to configure it.",
        ));
        no_outputs.set_margin(20);
        no_outputs.set_wrap(true);
        stack.add_titled(&no_outputs, "no-outputs", "No Outputs");
    }

    // Store forms in state
    {
        let mut s = state.lock().unwrap();
        s.head_forms = Some(new_forms);
    }
    let (input, value) = {
        let mut s = state.lock().unwrap();
        s.adjusting_global = true;
        (
            s.all_scale_input.clone(),
            s.heads.iter().find(|h| h.enabled).map(|h| h.scale),
        )
    };
    if let (Some(input), Some(value)) = (input, value) {
        input.set_value(value);
    }
    state.lock().unwrap().adjusting_global = false;
    update_ui(state);
}

/// Updates a specific head's form fields.
pub fn ui_reset_head(head_index: usize, fields: u32, state: &Arc<std::sync::Mutex<WdState>>) {
    let head = {
        let s = state.lock().unwrap();
        match s.heads.get(head_index) {
            Some(h) => h.clone(),
            None => return,
        }
    };

    let mut s = state.lock().unwrap();
    let form = match s.head_forms.as_mut().and_then(|f| f.get_mut(head_index)) {
        Some(f) => f,
        None => return,
    };
    // Need to temporarily take head_forms out to avoid borrow conflict
    // update_from_head only reads from head and writes to form widgets,
    // so this is safe.
    form.update_from_head(&head, fields);
    form.update_sensitivity();
}

/// Queues a canvas redraw by computing head positions from form values.
pub fn queue_canvas_draw(state: &Arc<std::sync::Mutex<WdState>>) {
    // Read form values first (immutable borrow of forms)
    let form_data: Vec<(bool, f64, f64, f64, f64, f64, usize, bool)> = {
        let s = state.lock().unwrap();
        let forms = match &s.head_forms {
            Some(f) => f,
            None => return,
        };
        forms
            .iter()
            .map(|f| {
                (
                    f.enabled.is_active(),
                    f.pos_x.value(),
                    f.pos_y.value(),
                    f.width.value(),
                    f.height.value(),
                    f.scale.value(),
                    f.rotation_index(),
                    f.flipped.is_active(),
                )
            })
            .collect()
    };

    // Now mutate state
    let mut s = state.lock().unwrap();
    s.render.fg_color = [0.0, 0.0, 0.0, 1.0];
    s.render.bg_color = [0.09, 0.12, 0.16, 1.0];
    s.render.border_color = [0.5, 0.5, 0.5, 1.0];
    s.render.selection_color = [0.26, 0.52, 0.96, 1.0];

    s.render.heads.clear();

    for (head_index, (enabled, pos_x, pos_y, w_f, h_f, scale, rot, flipped)) in
        form_data.iter().enumerate()
    {
        if !enabled {
            continue;
        }
        let x = *pos_x;
        let y = *pos_y;
        let mut w = *w_f as i32;
        let mut h = *h_f as i32;
        if *scale <= 0.0 {
            continue;
        }

        if *rot == 1 || *rot == 3 {
            std::mem::swap(&mut w, &mut h);
        }

        let x1 =
            ((x * s.zoom) - s.render.scroll_x as f64 - s.render.x_origin as f64).floor() as f32;
        let y1 =
            ((y * s.zoom) - s.render.scroll_y as f64 - s.render.y_origin as f64).floor() as f32;
        let x2 = x1 + (w as f64 * s.zoom / scale) as f32;
        let y2 = y1 + (h as f64 * s.zoom / scale) as f32;

        let head_data = crate::state::WdRenderHeadData {
            head_index,
            x1,
            y1,
            x2,
            y2,
            queued: crate::state::WdRenderHeadFlags {
                rotation: *rot as u8,
                x_invert: *flipped,
            },
            ..Default::default()
        };
        s.render.heads.push(head_data);
    }

    // Queue a redraw on the canvas
    if let Some(ref canvas) = s.canvas {
        canvas.queue_draw();
    }
}

/// Shows an error message in the info bar.
pub fn show_error(state: &Arc<std::sync::Mutex<WdState>>, message: &str) {
    show_message(state, gtk::MessageType::Error, message);
}

fn show_message(state: &Arc<std::sync::Mutex<WdState>>, kind: gtk::MessageType, message: &str) {
    let s = state.lock().unwrap();
    if let Some(info_label) = &s.info_label {
        info_label.set_text(message);
    }
    if let Some(info_bar) = &s.info_bar {
        info_bar.set_message_type(kind);
        info_bar.set_visible(true);
        info_bar.set_revealed(true);
    }
}

/// Hides the info bar.
pub fn hide_error(state: &Arc<std::sync::Mutex<WdState>>) {
    let s = state.lock().unwrap();
    if let Some(info_bar) = &s.info_bar {
        info_bar.set_revealed(false);
    }
}
