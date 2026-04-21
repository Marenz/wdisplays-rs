//! Per-output head form creation and management.
//!
//! Creates GTK form widgets for each display output, matching the
//! structure of the original `head.ui` Glade file.

use gtk::prelude::*;
use gtk::{Adjustment, Orientation, SpinButton};
use std::sync::Arc;

use crate::state::{WdHead, WlOutputTransform};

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
    /// The head this form represents.
    pub head: Option<WdHead>,
}

impl HeadForm {
    /// Creates a new head form with all widgets.
    pub fn new() -> Self {
        let form = gtk::Grid::new();
        form.set_margin_start(8);
        form.set_margin_end(8);
        form.set_margin_top(8);
        form.set_margin_bottom(8);
        form.set_row_spacing(8);
        form.set_column_spacing(16);
        form.set_row_homogeneous(true);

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

        // Row 4-5: Position and Size
        let pos_x_adj = Adjustment::new(0.0, 0.0, 16383.0, 1.0, 10.0, 0.0);
        let pos_y_adj = Adjustment::new(0.0, 0.0, 16383.0, 1.0, 10.0, 0.0);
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
        form.attach(&pos_label, 0, 4, 1, 2);
        form.attach(&pos_size_grid, 1, 4, 1, 2);

        // Row 6: Refresh rate
        let refresh_box = gtk::Box::new(Orientation::Horizontal, 8);
        refresh_box.set_halign(gtk::Align::Start);
        refresh_box.pack_start(&refresh, false, false, 0);
        let hz_label = gtk::Label::new(Some("Hz"));
        refresh_box.pack_start(&hz_label, false, false, 0);

        let refresh_label = gtk::Label::new(Some("_Refresh Rate"));
        refresh_label.set_use_underline(true);
        refresh_label.set_halign(gtk::Align::End);
        form.attach(&refresh_label, 0, 6, 1, 1);
        form.attach(&refresh_box, 1, 6, 1, 1);

        // Row 7: Transform (rotation radio buttons)
        let rotate_0 = gtk::RadioButton::with_label("Don't Rotate");
        let rotate_90 = gtk::RadioButton::with_label_from_widget(&rotate_0, "Rotate 90°");
        let rotate_180 = gtk::RadioButton::with_label_from_widget(&rotate_0, "Rotate 180°");
        let rotate_270 = gtk::RadioButton::with_label_from_widget(&rotate_0, "Rotate 270°");

        let rotate_box = gtk::Box::new(Orientation::Horizontal, 4);
        rotate_box.pack_start(&rotate_0, false, false, 0);
        rotate_box.pack_start(&rotate_90, false, false, 0);
        rotate_box.pack_start(&rotate_180, false, false, 0);
        rotate_box.pack_start(&rotate_270, false, false, 0);

        let rotate_label = gtk::Label::new(Some("_Transform"));
        rotate_label.set_use_underline(true);
        rotate_label.set_halign(gtk::Align::End);
        form.attach(&rotate_label, 0, 7, 1, 1);
        form.attach(&rotate_box, 1, 7, 1, 1);

        // Row 8: Flipped
        let flipped = gtk::CheckButton::with_label("_Flipped");
        flipped.set_use_underline(true);
        flipped.set_halign(gtk::Align::Start);
        form.attach(&flipped, 1, 8, 1, 1);

        HeadForm {
            form,
            enabled,
            description,
            physical_size,
            scale,
            pos_x,
            pos_y,
            width,
            height,
            refresh,
            flipped,
            head: None,
        }
    }

    /// Updates the form from a head's current state.
    pub fn update_from_head(&self, head: &WdHead, fields: u32) {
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
    fn update_sensitivity(&self) {
        let enabled = self.enabled.is_active();
        self.scale.set_sensitive(enabled);
        self.pos_x.set_sensitive(enabled);
        self.pos_y.set_sensitive(enabled);
        self.width.set_sensitive(enabled);
        self.height.set_sensitive(enabled);
        self.refresh.set_sensitive(enabled);
        self.flipped.set_sensitive(enabled);
    }
}
