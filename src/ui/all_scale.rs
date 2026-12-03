use super::update;
use crate::state::WdState;
use gtk::prelude::*;
use std::sync::{Arc, Mutex};

// For each axis, preserve the order and gaps of previously disjoint spans.
// Dimensions are transformed mode pixels; positions are logical pixels.
fn reflow(spans: &[(f64, f64, f64)], target: f64) -> Vec<f64> {
    let mut order: Vec<_> = (0..spans.len()).collect();
    order.sort_by(|&a, &b| spans[a].0.total_cmp(&spans[b].0));
    let mut result = vec![0.; spans.len()];
    for (n, &i) in order.iter().enumerate() {
        let (start, _, _) = spans[i];
        let base = spans[order[0]].2 / target;
        let mut constrained: Option<f64> = None;
        for &j in &order[..n] {
            let (left, pixels, scale) = spans[j];
            let gap = start - left - (pixels / scale).round();
            if gap >= 0. {
                let edge = result[j] + (pixels / target).round() + (gap * base).round();
                constrained = Some(constrained.map_or(edge, |v| v.max(edge)));
            }
        }
        result[i] = constrained.unwrap_or((start * base).round());
    }
    result
}

pub fn control(state: &Arc<Mutex<WdState>>) -> gtk::Box {
    let row = gtk::Box::new(gtk::Orientation::Horizontal, 6);
    row.set_margin(8);
    let input = gtk::SpinButton::with_range(0.1, 16., 0.05);
    input.set_digits(2);
    // Wheel gestures should not accidentally stage a desktop-wide reflow.
    input.connect_scroll_event(|_, _| glib::Propagation::Stop);
    input.set_value(
        state
            .lock()
            .unwrap()
            .heads
            .iter()
            .find(|h| h.enabled)
            .map_or(1., |h| h.scale),
    );
    input.set_tooltip_text(Some(
        "Stage this scale and reflow all enabled monitors together",
    ));
    row.pack_start(
        &gtk::Label::new(Some("All monitors · DPI scale")),
        true,
        false,
        0,
    );
    row.pack_start(&input, false, false, 0);
    state.lock().unwrap().all_scale_input = Some(input.clone());
    let weak = Arc::downgrade(state);
    let last_accepted = std::cell::Cell::new(input.value());
    input.connect_value_changed(move |input| {
        let Some(state) = weak.upgrade() else { return };
        if state.lock().unwrap().adjusting_global {
            last_accepted.set(input.value());
            return;
        }
        let target = input.value();
        let mut s = state.lock().unwrap();
        let mut xs = vec![];
        let mut ys = vec![];
        let mut widgets = vec![];
        for f in s
            .head_forms
            .iter()
            .flatten()
            .filter(|f| f.enabled.is_active())
        {
            let (mut w, mut h) = (f.width.value(), f.height.value());
            if f.rotation_index() % 2 == 1 {
                std::mem::swap(&mut w, &mut h);
            }
            xs.push((f.pos_x.value(), w, f.scale.value()));
            ys.push((f.pos_y.value(), h, f.scale.value()));
            widgets.push((f.scale.clone(), f.pos_x.clone(), f.pos_y.clone()));
        }
        let xs = reflow(&xs, target);
        let ys = reflow(&ys, target);
        if widgets.iter().enumerate().any(|(i, (_, x, y))| {
            !(x.adjustment().lower()..=x.adjustment().upper()).contains(&xs[i])
                || !(y.adjustment().lower()..=y.adjustment().upper()).contains(&ys[i])
        }) {
            s.adjusting_global = true;
            drop(s);
            input.set_value(last_accepted.get());
            state.lock().unwrap().adjusting_global = false;
            update::show_error(
                &state,
                "This scale would place a monitor outside the supported position range.",
            );
            return;
        }
        s.adjusting_global = true;
        drop(s);
        for (i, (scale, x, y)) in widgets.into_iter().enumerate() {
            scale.set_value(target);
            x.set_value(xs[i]);
            y.set_value(ys[i]);
        }
        state.lock().unwrap().adjusting_global = false;
        last_accepted.set(target);
        update::hide_error(&state);
        update::update_ui(&state);
    });
    row
}

#[test]
fn growing_adjacent_monitors_moves_the_neighbor_once() {
    assert_eq!(
        reflow(&[(0., 3840., 1.5), (2560., 2160., 1.5)], 1.),
        [0., 3840.]
    );
    assert_eq!(
        reflow(&[(1920., 3840., 2.), (0., 1920., 1.)], 0.8),
        [2400., 0.]
    );
}
