//! Per-output head form creation and management.
//!
//! Creates GTK form widgets for each display output, matching the
//! structure of the original `head.ui` Glade file. Each form holds
//! an index into the shared state's `heads` vector, and all callbacks
//! trigger `update_ui()` through the shared state.

use gtk::prelude::*;
use gtk::{Adjustment, Orientation};
use std::sync::Arc;

use crate::state::{WdState, WlOutputTransform};
use crate::ui::update;

/// Number of rotation options.
const NUM_ROTATIONS: usize = 4;

/// A form widget for a single output head.
pub struct HeadForm {
    /// The root grid widget.
    pub form: gtk::Grid,
    /// The enabled checkbox.
    pub enabled: gtk::CheckButton,
    /// Description label.
    pub description: gtk::Label,
    /// Physical size label.
    pub physical_size: gtk::Label,
    /// Scale spin button.
    pub scale: gtk::SpinButton,
    /// Mode combo box.
    pub mode_combo: gtk::ComboBoxText,
    /// X position spin button.
    pub pos_x: gtk::SpinButton,
    /// Y position spin button.
    pub pos_y: gtk::SpinButton,
    /// Width spin button.
    pub width: gtk::SpinButton,
    /// Height spin button.
    pub height: gtk::SpinButton,
    /// Refresh rate spin button.
    pub refresh: gtk::SpinButton,
    /// Flipped checkbox.
    pub flipped: gtk::CheckButton,
    /// Rotation radio buttons [0°, 90°, 180°, 270°].
    pub rotations: [gtk::RadioButton; NUM_ROTATIONS],
    /// Index into state.heads for this form.
    pub head_index: usize,
}

impl HeadForm {
    /// Creates a new head form wired to the shared state at the given head index.
    pub fn new(head_index: usize, state: &Arc<std::sync::Mutex<WdState>>) -> Self {
        let form = gtk::Grid::new();
        form.set_margin_start(8);
        form.set_margin_end(8);
        form.set_margin_top(8);
        form.set_margin_bottom(8);
        form.set_row_spacing(8);
        form.set_column_spacing(16);
        form.set_valign(gtk::Align::Start);

        // Row 0: Enabled checkbox
        let enabled = gtk::CheckButton::with_label("_Enabled");
        enabled.set_use_underline(true);
        enabled.set_halign(gtk::Align::Start);
        form.attach(&enabled, 1, 0, 1, 1);

        // Row 1: Description
        let description = gtk::Label::new(None);
        description.set_wrap(true);
        description.set_ellipsize(gtk::pango::EllipsizeMode::End);
        description.set_halign(gtk::Align::Start);
        form.attach(&description, 1, 1, 1, 1);

        let desc_label = gtk::Label::new(Some("Description"));
        desc_label.set_halign(gtk::Align::End);
        form.attach(&desc_label, 0, 1, 1, 1);

        // Row 2: Physical size
        let physical_size = gtk::Label::new(None);
        physical_size.set_wrap(true);
        physical_size.set_halign(gtk::Align::Start);
        form.attach(&physical_size, 1, 2, 1, 1);

        let phys_label = gtk::Label::new(Some("Physical Size"));
        phys_label.set_halign(gtk::Align::End);
        form.attach(&phys_label, 0, 2, 1, 1);

        // Row 3: Scale
        let scale_adj = Adjustment::new(1.0, 0.01, 99999.0, 0.1, 0.5, 0.0);
        let scale = gtk::SpinButton::new(Some(&scale_adj), 0.1, 2);
        scale.set_halign(gtk::Align::Start);
        scale.set_width_chars(9);
        scale.set_numeric(true);
        form.attach(&scale, 1, 3, 1, 1);

        let scale_label = gtk::Label::new(Some("DPI _Scale"));
        scale_label.set_use_underline(true);
        scale_label.set_halign(gtk::Align::End);
        form.attach(&scale_label, 0, 3, 1, 1);

        // Row 4: Mode selection combo box
        let mode_combo = gtk::ComboBoxText::new();
        mode_combo.set_halign(gtk::Align::Start);
        mode_combo.set_sensitive(false);
        form.attach(&mode_combo, 1, 4, 1, 1);

        let mode_label = gtk::Label::new(Some("_Mode"));
        mode_label.set_use_underline(true);
        mode_label.set_halign(gtk::Align::End);
        form.attach(&mode_label, 0, 4, 1, 1);

        // Row 5-6: Position and Size
        let pos_x_adj = Adjustment::new(0.0, -32768.0, 32767.0, 1.0, 10.0, 0.0);
        let pos_y_adj = Adjustment::new(0.0, -32768.0, 32767.0, 1.0, 10.0, 0.0);
        let width_adj = Adjustment::new(0.0, 0.0, 16383.0, 1.0, 10.0, 0.0);
        let height_adj = Adjustment::new(0.0, 0.0, 16383.0, 1.0, 10.0, 0.0);
        let refresh_adj = Adjustment::new(0.0, 0.0, 2147483.647, 1.0, 10.0, 0.0);

        let pos_x = gtk::SpinButton::new(Some(&pos_x_adj), 1.0, 0);
        pos_x.set_width_chars(6);
        pos_x.set_numeric(true);

        let pos_y = gtk::SpinButton::new(Some(&pos_y_adj), 1.0, 0);
        pos_y.set_width_chars(6);
        pos_y.set_numeric(true);

        let width = gtk::SpinButton::new(Some(&width_adj), 1.0, 0);
        width.set_width_chars(4);
        width.set_numeric(true);

        let height = gtk::SpinButton::new(Some(&height_adj), 1.0, 0);
        height.set_width_chars(4);
        height.set_numeric(true);

        let refresh = gtk::SpinButton::new(Some(&refresh_adj), 1.0, 3);
        refresh.set_width_chars(9);
        refresh.set_numeric(true);

        // Position + Size grid
        let pos_size_grid = gtk::Grid::new();
        pos_size_grid.set_row_spacing(8);
        pos_size_grid.set_column_spacing(4);

        pos_size_grid.attach(&pos_x, 0, 0, 1, 1);
        pos_size_grid.attach(&pos_y, 2, 0, 1, 1);
        pos_size_grid.attach(&width, 0, 1, 1, 1);
        let times_label = gtk::Label::new(Some("×"));
        pos_size_grid.attach(&times_label, 1, 1, 1, 1);
        pos_size_grid.attach(&height, 2, 1, 1, 1);

        let pos_label = gtk::Label::new(Some("_Position"));
        pos_label.set_use_underline(true);
        pos_label.set_halign(gtk::Align::End);
        form.attach(&pos_label, 0, 5, 1, 1);
        let size_label = gtk::Label::new(Some("Size"));
        size_label.set_halign(gtk::Align::End);
        form.attach(&size_label, 0, 6, 1, 1);
        form.attach(&pos_size_grid, 1, 5, 1, 2);

        // Row 7: Refresh rate
        let refresh_box = gtk::Box::new(Orientation::Horizontal, 8);
        refresh_box.set_halign(gtk::Align::Start);
        refresh_box.pack_start(&refresh, false, false, 0);
        let hz_label = gtk::Label::new(Some("Hz"));
        refresh_box.pack_start(&hz_label, false, false, 0);

        let refresh_label = gtk::Label::new(Some("_Refresh Rate"));
        refresh_label.set_use_underline(true);
        refresh_label.set_halign(gtk::Align::End);
        form.attach(&refresh_label, 0, 7, 1, 1);
        form.attach(&refresh_box, 1, 7, 1, 1);

        // Row 8: Transform (rotation radio buttons)
        let rotate_0 = gtk::RadioButton::with_label("0°");
        let rotate_90 = gtk::RadioButton::with_label_from_widget(&rotate_0, "90°");
        let rotate_180 = gtk::RadioButton::with_label_from_widget(&rotate_0, "180°");
        let rotate_270 = gtk::RadioButton::with_label_from_widget(&rotate_0, "270°");
        let rotations = [rotate_0, rotate_90, rotate_180, rotate_270];

        let rotate_box = gtk::Box::new(Orientation::Horizontal, 4);
        for r in &rotations {
            rotate_box.pack_start(r, false, false, 0);
        }

        let rotate_label = gtk::Label::new(Some("_Transform"));
        rotate_label.set_use_underline(true);
        rotate_label.set_halign(gtk::Align::End);
        form.attach(&rotate_label, 0, 8, 1, 1);
        form.attach(&rotate_box, 1, 8, 1, 1);

        // Row 9: Flipped
        let flipped = gtk::CheckButton::with_label("_Flipped");
        flipped.set_use_underline(true);
        flipped.set_halign(gtk::Align::Start);
        form.attach(&flipped, 1, 9, 1, 1);

        // Wire callbacks — each triggers update_ui on change
        let state_cb = state.clone();
        enabled.connect_toggled(move |_| {
            update::update_ui(&state_cb);
        });

        let state_cb = state.clone();
        scale.connect_value_changed(move |_| {
            update::update_ui(&state_cb);
        });

        let state_cb = state.clone();
        pos_x.connect_value_changed(move |_| {
            update::update_ui(&state_cb);
        });

        let state_cb = state.clone();
        pos_y.connect_value_changed(move |_| {
            update::update_ui(&state_cb);
        });

        let state_cb = state.clone();
        width.connect_value_changed(move |_| {
            update::update_ui(&state_cb);
        });

        let state_cb = state.clone();
        height.connect_value_changed(move |_| {
            update::update_ui(&state_cb);
        });

        let state_cb = state.clone();
        refresh.connect_value_changed(move |_| {
            update::update_ui(&state_cb);
        });

        let state_cb = state.clone();
        flipped.connect_toggled(move |_| {
            update::update_ui(&state_cb);
        });

        for rotation in &rotations {
            let state_cb = state.clone();
            rotation.connect_toggled(move |_| {
                update::update_ui(&state_cb);
            });
        }

        // Mode combo box: update width/height/refresh on select
        let form_ref = (width.clone(), height.clone(), refresh.clone());
        let state_for_combo = state.clone();
        let head_idx = head_index;
        mode_combo.connect_changed(move |combo| {
            let idx = combo.active().unwrap_or(0) as usize;
            let s = state_for_combo.lock().unwrap();
            let head = match s.heads.get(head_idx) {
                Some(h) => h,
                None => return,
            };
            let mode = match head.modes.get(idx) {
                Some(m) => m,
                None => return,
            };
            let (width, height, refresh) = (mode.width, mode.height, mode.refresh);
            // GTK emits value-changed synchronously; those handlers also lock state.
            drop(s);
            let (w_clone, h_clone, r_clone) = &form_ref;
            w_clone.set_value(width as f64);
            h_clone.set_value(height as f64);
            r_clone.set_value(refresh as f64 / 1000.0);
            update::update_ui(&state_for_combo);
        });

        Self {
            form,
            enabled,
            description,
            physical_size,
            scale,
            mode_combo,
            pos_x,
            pos_y,
            width,
            height,
            refresh,
            flipped,
            rotations,
            head_index,
        }
    }

    /// Updates the form from a head's current state.
    pub fn update_from_head(&self, head: &crate::state::WdHead, fields: u32) {
        const FIELD_ENABLED: u32 = 1 << 1;
        const FIELD_DESCRIPTION: u32 = 1 << 2;
        const FIELD_PHYSICAL_SIZE: u32 = 1 << 3;
        const FIELD_SCALE: u32 = 1 << 4;
        const FIELD_POSITION: u32 = 1 << 5;
        const FIELD_MODE: u32 = 1 << 6;
        const FIELD_TRANSFORM: u32 = 1 << 7;

        if fields & FIELD_ENABLED != 0 {
            self.enabled.set_active(head.enabled);
            self.update_sensitivity();
        }
        if fields & FIELD_DESCRIPTION != 0 {
            self.description
                .set_text(head.description.as_deref().unwrap_or(""));
        }
        if fields & FIELD_PHYSICAL_SIZE != 0 {
            let phys_str = format!("{}mm × {}mm", head.physical_width, head.physical_height);
            self.physical_size.set_text(&phys_str);
        }
        if fields & FIELD_SCALE != 0 {
            self.scale.set_value(head.scale);
        }
        // Populate mode combo box from head.modes
        let current_mode_index = if head.enabled && head.mode.is_some() {
            let m = head.mode.as_ref().unwrap();
            head.modes.iter().position(|mode| {
                mode.width == m.width && mode.height == m.height && mode.refresh == m.refresh
            })
        } else {
            None
        };
        self.mode_combo.remove_all();
        for mode in &head.modes {
            let label = format!(
                "{}×{}@{:.1}Hz{}",
                mode.width,
                mode.height,
                mode.refresh as f64 / 1000.0,
                if mode.preferred { " (preferred)" } else { "" }
            );
            self.mode_combo.append_text(&label);
        }
        if let Some(idx) = current_mode_index {
            self.mode_combo.set_active(Some(idx as u32));
        } else if !head.modes.is_empty() {
            self.mode_combo.set_active(Some(0));
        }
        if fields & FIELD_POSITION != 0 {
            self.pos_x.set_value(head.x as f64);
            self.pos_y.set_value(head.y as f64);
        }
        if fields & FIELD_MODE != 0 {
            let (w, h, r) = if head.enabled && head.mode.is_some() {
                let m = head.mode.as_ref().unwrap();
                (m.width, m.height, m.refresh)
            } else {
                (
                    head.custom_mode.width,
                    head.custom_mode.height,
                    head.custom_mode.refresh,
                )
            };
            self.width.set_value(w as f64);
            self.height.set_value(h as f64);
            self.refresh.set_value(r as f64 / 1000.0);
        }
        if fields & FIELD_TRANSFORM != 0 {
            let rot_idx = match head.transform {
                WlOutputTransform::Rotate90 | WlOutputTransform::FlippedRotate90 => 1,
                WlOutputTransform::Rotate180 | WlOutputTransform::FlippedRotate180 => 2,
                WlOutputTransform::Rotate270 | WlOutputTransform::FlippedRotate270 => 3,
                _ => 0,
            };
            self.rotations[rot_idx].set_active(true);
            self.flipped.set_active(matches!(
                head.transform,
                WlOutputTransform::Flipped
                    | WlOutputTransform::FlippedRotate90
                    | WlOutputTransform::FlippedRotate180
                    | WlOutputTransform::FlippedRotate270
            ));
        }
    }

    /// Updates sensitivity of form fields based on enabled state.
    pub fn update_sensitivity(&self) {
        let enabled = self.enabled.is_active();
        self.scale.set_sensitive(enabled);
        self.mode_combo.set_sensitive(enabled);
        self.pos_x.set_sensitive(enabled);
        self.pos_y.set_sensitive(enabled);
        self.width.set_sensitive(enabled);
        self.height.set_sensitive(enabled);
        self.refresh.set_sensitive(enabled);
        self.flipped.set_sensitive(enabled);
        for r in &self.rotations {
            r.set_sensitive(enabled);
        }
    }

    /// Returns the currently selected rotation index (0..4).
    pub fn rotation_index(&self) -> usize {
        self.rotations
            .iter()
            .position(|r| r.is_active())
            .unwrap_or(0)
    }

    /// Reads current form values and returns the transform.
    pub fn transform_from_form(&self) -> WlOutputTransform {
        let flipped = self.flipped.is_active();
        match self.rotation_index() {
            0 if flipped => WlOutputTransform::Flipped,
            0 => WlOutputTransform::Normal,
            1 if flipped => WlOutputTransform::FlippedRotate90,
            1 => WlOutputTransform::Rotate90,
            2 if flipped => WlOutputTransform::FlippedRotate180,
            2 => WlOutputTransform::Rotate180,
            3 if flipped => WlOutputTransform::FlippedRotate270,
            3 => WlOutputTransform::Rotate270,
            _ => WlOutputTransform::Normal,
        }
    }
}
