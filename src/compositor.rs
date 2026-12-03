//! Read and apply atomic wlr-output-management configurations.
use crate::state::{WdHead, WdMode, WlOutputTransform as T};
use anyhow::{Context, Result, ensure};
use std::collections::HashMap;
use wayland_client::backend::ObjectId;
use wayland_client::{
    Connection, Dispatch, Proxy, QueueHandle, WEnum,
    globals::{GlobalListContents, registry_queue_init},
    protocol::{wl_output::Transform, wl_registry},
};
use wayland_protocols_wlr::output_management::v1::client::{
    zwlr_output_configuration_head_v1 as config_head, zwlr_output_configuration_v1 as config,
    zwlr_output_head_v1 as head, zwlr_output_manager_v1 as manager, zwlr_output_mode_v1 as mode,
};

#[derive(Default)]
struct Snapshot {
    watching: bool,
    committed: Option<Vec<WdHead>>,
    heads: Vec<Head>,
    modes: HashMap<ObjectId, WdMode>,
    serial: Option<u32>,
    outcome: Option<Result<()>>,
}
struct Head {
    id: ObjectId,
    data: WdHead,
    modes: Vec<ObjectId>,
    current: Option<ObjectId>,
}

type Session = (
    Connection,
    wayland_client::EventQueue<Snapshot>,
    manager::ZwlrOutputManagerV1,
    Snapshot,
);

fn open() -> Result<Session> {
    let conn = Connection::connect_to_env()?;
    let (globals, mut queue) = registry_queue_init::<Snapshot>(&conn)?;
    let manager = globals.bind(&queue.handle(), 1..=4, ())?;
    let mut state = Snapshot::default();
    queue.roundtrip(&mut state)?;
    ensure!(
        state.serial.is_some(),
        "no complete output-management snapshot"
    );
    Ok((conn, queue, manager, state))
}

pub fn snapshot() -> Result<Vec<WdHead>> {
    let (_, _, _, state) = open()?;
    Ok(materialize(&state))
}

/// Dispatch output events alongside GTK, publishing only complete manager batches.
pub fn watch(mut changed: impl FnMut(Vec<WdHead>) + 'static) -> Result<()> {
    use std::os::fd::{AsFd, AsRawFd};
    let (conn, mut queue, manager, mut state) = open()?;
    state.watching = true;
    changed(materialize(&state));
    let fd = conn.as_fd().as_raw_fd();
    glib::source::unix_fd_add_local(
        fd,
        glib::IOCondition::IN | glib::IOCondition::HUP | glib::IOCondition::ERR,
        move |_, condition| {
            let _keep_alive = (&conn, &manager);
            if condition.intersects(glib::IOCondition::HUP | glib::IOCondition::ERR) {
                tracing::warn!("Output monitor disconnected");
                return glib::ControlFlow::Break;
            }
            if let Some(read) = queue.prepare_read()
                && let Err(e) = read.read()
            {
                tracing::warn!("Output monitor read failed: {e}");
                return glib::ControlFlow::Break;
            }
            if let Err(e) = queue.dispatch_pending(&mut state) {
                tracing::warn!("Output event dispatch failed: {e}");
                return glib::ControlFlow::Break;
            }
            if let Some(heads) = state.committed.take() {
                changed(heads);
            }
            glib::ControlFlow::Continue
        },
    );
    Ok(())
}
fn materialize(state: &Snapshot) -> Vec<WdHead> {
    state
        .heads
        .iter()
        .map(|h| {
            let mut data = h.data.clone();
            data.mode = h
                .current
                .as_ref()
                .and_then(|id| state.modes.get(id).cloned());
            data.modes = h
                .modes
                .iter()
                .filter_map(|id| state.modes.get(id).cloned())
                .collect();
            tracing::info!(output=%h.data.name,scale=h.data.scale,"Read Wayland output head");
            data
        })
        .collect()
}
fn mode_key(m: &WdMode) -> (i32, i32, i32) {
    (m.width, m.height, m.refresh)
}

pub fn apply(before: &[WdHead], desired: &[WdHead]) -> Result<Vec<WdHead>> {
    let (conn, mut queue, manager, mut state) = open()?;
    let mut enabled_count = 0;
    let mut by_name: HashMap<_, _> = before
        .iter()
        .zip(desired)
        .map(|(old, new)| (&old.name, (old, new)))
        .collect();
    ensure!(
        by_name.len() == state.heads.len() && before.len() == desired.len(),
        "Outputs changed; reopen the window to reload them"
    );
    let qh = queue.handle();
    let cfg = manager.create_configuration(state.serial.unwrap(), &qh, ());
    for head in &state.heads {
        let live = &head.data;
        let (old, new) = by_name
            .remove(&live.name)
            .context("Output connectors changed; reopen the window to reload them")?;
        let current = head
            .current
            .as_ref()
            .and_then(|id| state.modes.get(id))
            .map(mode_key);
        // A compositor/layout daemon can settle fields after our last snapshot.
        // Rebase the edits onto this serial, leaving untouched fields live.
        let enabled = if old.enabled == new.enabled {
            live.enabled
        } else {
            new.enabled
        };
        let proxy = head::ZwlrOutputHeadV1::from_id(&conn, head.id.clone())?;
        if !enabled {
            cfg.disable_head(&proxy);
            continue;
        }
        enabled_count += 1;
        ensure!(
            new.scale.is_finite() && new.scale >= 1. / 256. && new.scale < 8388608.,
            "Invalid scale for {}",
            new.name
        );
        let ch = cfg.enable_head(&proxy, &qh, ());
        let wanted = new.mode.as_ref().map(mode_key).unwrap_or((
            new.custom_mode.width,
            new.custom_mode.height,
            new.custom_mode.refresh,
        ));
        let previous = old.mode.as_ref().map(mode_key).unwrap_or((
            old.custom_mode.width,
            old.custom_mode.height,
            old.custom_mode.refresh,
        ));
        let enabling = !live.enabled && enabled;
        if (enabling || wanted != previous) && Some(wanted) != current {
            if let Some(id) = head
                .modes
                .iter()
                .find(|id| state.modes.get(id).map(mode_key) == Some(wanted))
            {
                ch.set_mode(&mode::ZwlrOutputModeV1::from_id(&conn, id.clone())?);
            } else if wanted != (0, 0, 0) || old.enabled {
                ensure!(
                    wanted.0 > 0 && wanted.1 > 0 && wanted.2 >= 0,
                    "Invalid custom mode for {}",
                    new.name
                );
                ch.set_custom_mode(wanted.0, wanted.1, wanted.2);
            } // Newly enabled without a selected mode: compositor chooses the default.
        }
        ch.set_position(
            if enabling || old.x != new.x {
                new.x
            } else {
                live.x
            },
            if enabling || old.y != new.y {
                new.y
            } else {
                live.y
            },
        );
        ch.set_scale(
            if enabling || (old.scale * 100.).round() != (new.scale * 100.).round() {
                new.scale
            } else {
                live.scale
            },
        );
        ch.set_transform(
            match if enabling || old.transform != new.transform {
                new.transform
            } else {
                live.transform
            } {
                T::Normal => Transform::Normal,
                T::Rotate90 => Transform::_90,
                T::Rotate180 => Transform::_180,
                T::Rotate270 => Transform::_270,
                T::Flipped => Transform::Flipped,
                T::FlippedRotate90 => Transform::Flipped90,
                T::FlippedRotate180 => Transform::Flipped180,
                T::FlippedRotate270 => Transform::Flipped270,
            },
        );
    }
    ensure!(enabled_count > 0, "At least one output must remain enabled");
    let previous = materialize(&state);
    cfg.apply();
    while state.outcome.is_none() {
        queue.blocking_dispatch(&mut state)?;
    }
    cfg.destroy();
    state.outcome.unwrap().map(|()| previous)
}

wayland_client::delegate_noop!(Snapshot: ignore config_head::ZwlrOutputConfigurationHeadV1);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "requires a private two-output headless River instance"]
    fn apply_to_isolated_headless_outputs() {
        assert!(std::env::var_os("WAYLAND_SOCKET").is_none());
        assert!(matches!(
            std::env::var("WAYLAND_DISPLAY").as_deref(),
            Ok("wayland-0" | "wayland-1")
        ));
        assert!(
            std::env::var("XDG_RUNTIME_DIR")
                .unwrap()
                .contains("/wdisplays-test-")
        );
        let before = snapshot().unwrap();
        assert_eq!(before.len(), 2);
        assert!(
            before
                .iter()
                .all(|h| h.enabled && h.name.starts_with("HEADLESS-"))
        );
        let mut desired = before.clone();
        desired[0].scale = 1.25;
        desired[0].x = 25;
        desired[0].transform = T::FlippedRotate90;
        apply(&before, &desired).unwrap();
        let after = snapshot().unwrap();
        let h = after.iter().find(|h| h.name == desired[0].name).unwrap();
        assert_eq!((h.scale, h.x, h.transform), (1.25, 25, T::FlippedRotate90));
        // Simulate an editor which still has the old snapshot. A second Apply
        // must change only its newly edited field, preserving the settled layout.
        let mut next = before.clone();
        next[0].y += 48;
        apply(&before, &next).unwrap();
        let again = snapshot().unwrap();
        let h = again.iter().find(|h| h.name == next[0].name).unwrap();
        assert_eq!(
            (h.scale, h.x, h.y, h.transform),
            (1.25, 25, next[0].y, T::FlippedRotate90)
        );
    }
}
impl Dispatch<config::ZwlrOutputConfigurationV1, ()> for Snapshot {
    fn event(
        s: &mut Self,
        _: &config::ZwlrOutputConfigurationV1,
        e: config::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        s.outcome = Some(match e {
            config::Event::Succeeded => Ok(()),
            config::Event::Failed => Err(anyhow::anyhow!(
                "The compositor rejected this output configuration"
            )),
            config::Event::Cancelled => Err(anyhow::anyhow!(
                "Output configuration became outdated before it could be applied"
            )),
            _ => return,
        });
    }
}
impl Dispatch<wl_registry::WlRegistry, GlobalListContents> for Snapshot {
    fn event(
        _: &mut Self,
        _: &wl_registry::WlRegistry,
        _: wl_registry::Event,
        _: &GlobalListContents,
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}
impl Dispatch<manager::ZwlrOutputManagerV1, ()> for Snapshot {
    wayland_client::event_created_child!(Snapshot,manager::ZwlrOutputManagerV1,[manager::EVT_HEAD_OPCODE => (head::ZwlrOutputHeadV1,())]);
    fn event(
        s: &mut Self,
        _: &manager::ZwlrOutputManagerV1,
        e: manager::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        if !s.watching && s.serial.is_some() {
            return;
        }
        match e {
            manager::Event::Head { head } => s.heads.push(Head {
                id: head.id(),
                data: WdHead {
                    id: head.id().protocol_id(),
                    ..Default::default()
                },
                modes: vec![],
                current: None,
            }),
            manager::Event::Done { serial } => {
                s.serial = Some(serial);
                if s.watching {
                    s.committed = Some(materialize(s));
                }
            }
            _ => (),
        }
    }
}
impl Dispatch<head::ZwlrOutputHeadV1, ()> for Snapshot {
    wayland_client::event_created_child!(Snapshot,head::ZwlrOutputHeadV1,[head::EVT_MODE_OPCODE => (mode::ZwlrOutputModeV1,())]);
    fn event(
        s: &mut Self,
        p: &head::ZwlrOutputHeadV1,
        e: head::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        if !s.watching && s.serial.is_some() {
            return;
        }
        let Some(h) = s.heads.iter_mut().find(|h| h.id == p.id()) else {
            return;
        };
        match e {
            head::Event::Name { name } => h.data.name = name,
            head::Event::Description { description } => h.data.description = Some(description),
            head::Event::Scale { scale } => h.data.scale = scale,
            head::Event::Enabled { enabled } => h.data.enabled = enabled != 0,
            head::Event::Position { x, y } => {
                h.data.x = x;
                h.data.y = y;
            }
            head::Event::PhysicalSize { width, height } => {
                h.data.physical_width = width;
                h.data.physical_height = height;
            }
            head::Event::Mode { mode } => {
                h.modes.push(mode.id());
                s.modes.insert(
                    mode.id(),
                    WdMode {
                        width: 0,
                        height: 0,
                        refresh: 0,
                        preferred: false,
                    },
                );
            }
            head::Event::CurrentMode { mode } => h.current = Some(mode.id()),
            head::Event::Transform {
                transform: WEnum::Value(t),
            } => {
                h.data.transform = match t {
                    Transform::_90 => T::Rotate90,
                    Transform::_180 => T::Rotate180,
                    Transform::_270 => T::Rotate270,
                    Transform::Flipped => T::Flipped,
                    Transform::Flipped90 => T::FlippedRotate90,
                    Transform::Flipped180 => T::FlippedRotate180,
                    Transform::Flipped270 => T::FlippedRotate270,
                    _ => T::Normal,
                }
            }
            head::Event::Finished => s.heads.retain(|h| h.id != p.id()),
            _ => (),
        }
    }
}
impl Dispatch<mode::ZwlrOutputModeV1, ()> for Snapshot {
    fn event(
        s: &mut Self,
        p: &mode::ZwlrOutputModeV1,
        e: mode::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        if !s.watching && s.serial.is_some() {
            return;
        }
        let Some(m) = s.modes.get_mut(&p.id()) else {
            return;
        };
        match e {
            mode::Event::Size { width, height } => {
                m.width = width;
                m.height = height;
            }
            mode::Event::Refresh { refresh } => m.refresh = refresh,
            mode::Event::Preferred => m.preferred = true,
            mode::Event::Finished => {
                s.modes.remove(&p.id());
            }
            _ => (),
        }
    }
}
