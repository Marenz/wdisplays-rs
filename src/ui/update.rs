//! UI update logic for wdisplays.
//!
//! Functions for updating the UI when outputs change,
//! checking for pending changes, and applying/canceling configuration changes.

use gtk::prelude::*;
use std::sync::Arc;

use crate::state::{WdHead, WdState, WlOutputTransform};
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

/// Updates the UI stack to reflect current heads.
///
/// Creates new form widgets for new heads, updates existing ones,
/// and removes forms for heads that no longer exist.
pub fn ui_reset_heads(state: &Arc<std::sync::Mutex<WdState>>) {
    let s = state.lock().unwrap();
    let stack = match &s.stack {
        Some(s) => s.clone(),
        None => return,
    };

    // Remove placeholder if it exists
    if let Some(child) = stack.child_by_name("no-outputs") {
        stack.remove(&child);
    }

    // Count existing form pages
    let mut existing_pages: Vec<(String, gtk::Widget)> = Vec::new();
    // We track page names to know which heads we've created forms for

    let heads = s.heads.clone();
    for (i, head) in heads.iter().enumerate() {
        let page_name = format!("{}", i);

        // Check if page already exists
        if let Some(existing) = stack.child_by_name(&page_name) {
            // Update existing form - but we need to store head references
            // For now, just skip; full implementation will track heads per form
            continue;
        }

        // Create new form for this head
        let form = HeadForm::new();
        form.update_from_head(head, WD_FIELDS_ALL);
        form.form.show_all();

        stack.add_titled(&form.form, &page_name, &head.name);
    }

    // If no heads, show placeholder
    if heads.is_empty() {
        let no_outputs = gtk::Label::new(Some(
            "No outputs connected.\n\nConnect a display to configure it.",
        ));
        no_outputs.set_margin(20);
        no_outputs.set_wrap(true);
        stack.add_titled(&no_outputs, "no-outputs", "No Outputs");
    }
}

/// Updates a specific head's form fields.
pub fn ui_reset_head(head: &WdHead, fields: u32, state: &Arc<std::sync::Mutex<WdState>>) {
    let _ = (head, fields, state);
    // TODO: Find form by head pointer and update specific fields
}

/// Checks if any form values differ from the current head state.
pub fn has_changes(state: &Arc<std::sync::Mutex<WdState>>) -> bool {
    // TODO: Compare form values against head state
    let _ = state;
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

/// Shows an error message in the info bar.
pub fn show_error(state: &Arc<std::sync::Mutex<WdState>>, message: &str) {
    let s = state.lock().unwrap();
    if let Some(info_label) = &s.info_label {
        info_label.set_text(message);
    }
    if let Some(info_bar) = &s.info_bar {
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
