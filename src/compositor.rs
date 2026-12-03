//! Read one atomic output-management snapshot, through the manager's first `done`.
use crate::state::{WdHead, WdMode, WlOutputTransform as T};
use anyhow::{Result, ensure};
use std::collections::HashMap;
use wayland_client::backend::ObjectId;
use wayland_client::{
    Connection, Dispatch, Proxy, QueueHandle, WEnum,
    globals::{GlobalListContents, registry_queue_init},
    protocol::{wl_output::Transform, wl_registry},
};
use wayland_protocols_wlr::output_management::v1::client::{
    zwlr_output_head_v1 as head, zwlr_output_manager_v1 as manager, zwlr_output_mode_v1 as mode,
};

#[derive(Default)]
struct Snapshot {
    heads: Vec<Head>,
    modes: HashMap<ObjectId, WdMode>,
    done: bool,
}
struct Head {
    id: ObjectId,
    data: WdHead,
    modes: Vec<ObjectId>,
    current: Option<ObjectId>,
}

pub fn snapshot() -> Result<Vec<WdHead>> {
    let conn = Connection::connect_to_env()?;
    let (globals, mut queue) = registry_queue_init::<Snapshot>(&conn)?;
    let _manager: manager::ZwlrOutputManagerV1 = globals.bind(&queue.handle(), 1..=4, ())?;
    let mut state = Snapshot::default();
    queue.roundtrip(&mut state)?;
    ensure!(state.done, "no complete output-management snapshot");
    Ok(state
        .heads
        .into_iter()
        .map(|mut h| {
            h.data.mode = h.current.and_then(|id| state.modes.get(&id).cloned());
            h.data.modes = h
                .modes
                .iter()
                .filter_map(|id| state.modes.get(id).cloned())
                .collect();
            tracing::info!(output=%h.data.name,scale=h.data.scale,"Read Wayland output head");
            h.data
        })
        .collect())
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
        if s.done {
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
            manager::Event::Done { .. } => s.done = true,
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
        if s.done {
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
        if s.done {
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
