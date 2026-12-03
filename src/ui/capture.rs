//! Native, memory-only live output thumbnails. One reusable SHM buffer per session.
use super::update;
use crate::state::WdState;
use anyhow::{Context, Result, ensure};
use gtk::{
    gdk_pixbuf::{Colorspace, InterpType, Pixbuf, PixbufRotation},
    prelude::*,
};
use std::{
    collections::BTreeMap,
    fs::File,
    os::{fd::AsFd, unix::fs::FileExt},
    sync::{Arc, Mutex},
    time::Duration,
};
use wayland_client::{
    Connection, Dispatch, EventQueue, QueueHandle, WEnum,
    globals::{GlobalListContents, registry_queue_init},
    protocol::{wl_buffer, wl_output, wl_registry, wl_shm, wl_shm_pool},
};
use wayland_protocols::ext::{
    image_capture_source::v1::client::{
        ext_image_capture_source_v1 as source,
        ext_output_image_capture_source_manager_v1 as sources,
    },
    image_copy_capture::v1::client::{
        ext_image_copy_capture_frame_v1 as frame, ext_image_copy_capture_manager_v1 as manager,
        ext_image_copy_capture_session_v1 as session,
    },
};
use wl_shm::Format;

#[derive(Default)]
struct Output {
    name: String,
    output: Option<wl_output::WlOutput>,
    session: Option<session::ExtImageCopyCaptureSessionV1>,
    pending: Constraints,
    constraints: Option<Constraints>,
    buffer: Option<Buffer>,
    busy: bool,
    transform: u32,
    image: Option<Pixbuf>,
    native: Option<Pixbuf>,
    target: Option<(i32, i32)>,
    rendered_size: Option<(i32, i32)>,
    stopped: bool,
}
#[derive(Default, PartialEq, Eq)]
struct Constraints {
    width: u32,
    height: u32,
    format: Option<Format>,
}
struct Buffer {
    file: File,
    wl: wl_buffer::WlBuffer,
    spec: Constraints,
    fresh: bool,
}
impl Drop for Buffer {
    fn drop(&mut self) {
        self.wl.destroy();
    }
}
impl Buffer {
    fn new(spec: &Constraints, shm: &wl_shm::WlShm, q: &QueueHandle<State>) -> Result<Self> {
        let (w, h) = (spec.width, spec.height);
        let bpp = if matches!(spec.format, Some(Format::Rgb888 | Format::Bgr888)) {
            3
        } else {
            4
        };
        let bytes = u64::from(w) * u64::from(h) * u64::from(bpp);
        ensure!(
            w > 0 && h > 0 && bytes <= 256 * 1024 * 1024,
            "unsupported capture dimensions {w}×{h}"
        );
        let format = spec
            .format
            .context("compositor did not offer a supported SHM pixel format")?;
        let file = File::from(rustix::fs::memfd_create(
            "wdisplays-frame",
            rustix::fs::MemfdFlags::CLOEXEC,
        )?);
        file.set_len(bytes)?;
        let pool = shm.create_pool(file.as_fd(), bytes as i32, q, ());
        let wl = pool.create_buffer(0, w as i32, h as i32, (w * bpp) as i32, format, q, ());
        pool.destroy();
        Ok(Self {
            file,
            wl,
            spec: Constraints {
                width: w,
                height: h,
                format: Some(format),
            },
            fresh: true,
        })
    }
    fn image(&self) -> Result<Pixbuf> {
        let (w, h) = (self.spec.width as usize, self.spec.height as usize);
        let bpp = if matches!(self.spec.format, Some(Format::Rgb888 | Format::Bgr888)) {
            3
        } else {
            4
        };
        let mut raw = vec![0; w * h * bpp];
        self.file.read_exact_at(&mut raw, 0)?;
        let fmt = self.spec.format.unwrap();
        let pixels = if fmt == Format::Bgr888 {
            raw
        } else {
            let mut pixels = Vec::with_capacity(w * h * 3);
            for pixel in raw.chunks_exact(bpp) {
                if bpp == 3 {
                    pixels.extend_from_slice(&[pixel[2], pixel[1], pixel[0]]);
                    continue;
                }
                let p = u32::from_ne_bytes(pixel.try_into().unwrap());
                let (mut r, g, mut b) = match fmt {
                    Format::Xrgb2101010
                    | Format::Argb2101010
                    | Format::Xbgr2101010
                    | Format::Abgr2101010 => ((p >> 22) as u8, (p >> 12) as u8, (p >> 2) as u8),
                    _ => ((p >> 16) as u8, (p >> 8) as u8, p as u8),
                };
                if matches!(
                    fmt,
                    Format::Xbgr8888 | Format::Abgr8888 | Format::Xbgr2101010 | Format::Abgr2101010
                ) {
                    std::mem::swap(&mut r, &mut b);
                }
                pixels.extend_from_slice(&[r, g, b]);
            }
            pixels
        };
        Ok(Pixbuf::from_mut_slice(
            pixels,
            Colorspace::Rgb,
            false,
            8,
            w as i32,
            h as i32,
            (w * 3) as i32,
        ))
    }
}
impl Output {
    fn resize(&mut self) -> Result<()> {
        let (Some(native), Some((w, h))) = (&self.native, self.target) else {
            return Ok(());
        };
        let transform = self.transform;
        let (w, h) = if transform % 2 == 1 { (h, w) } else { (w, h) };
        // Beyond native resolution Cairo can enlarge the source without allocating
        // arbitrarily large off-screen buffers at extreme preview zoom levels.
        let size = (w.clamp(1, native.width()), h.clamp(1, native.height()));
        if self.rendered_size == Some(size) {
            return Ok(());
        }
        let mut pic = if size == (native.width(), native.height()) {
            native.clone()
        } else {
            native
                .scale_simple(size.0, size.1, InterpType::Bilinear)
                .context("resize thumbnail")?
        };
        // The metadata describes the transform already applied to the frame.
        // Undo rotation first, then undo the optional horizontal flip.
        let rotation = match transform % 4 {
            1 => PixbufRotation::Clockwise,
            2 => PixbufRotation::Upsidedown,
            3 => PixbufRotation::Counterclockwise,
            _ => PixbufRotation::None,
        };
        if rotation != PixbufRotation::None {
            pic = pic.rotate_simple(rotation).context("rotate thumbnail")?;
        }
        if transform >= 4 {
            pic = pic.flip(true).context("flip thumbnail")?;
        }
        self.image = Some(pic);
        self.rendered_size = Some(size);
        Ok(())
    }
}

#[derive(Default)]
struct State {
    outputs: BTreeMap<u32, Output>,
    error: Option<String>,
}
struct Stream {
    conn: Connection,
    queue: EventQueue<State>,
    state: State,
    shm: wl_shm::WlShm,
}
impl Stream {
    fn open(names: &[String]) -> Result<Self> {
        let conn = Connection::connect_to_env()?;
        let (globals, mut queue) = registry_queue_init::<State>(&conn)?;
        let q = queue.handle();
        let mut state = State::default();
        let sources: sources::ExtOutputImageCaptureSourceManagerV1 = globals.bind(&q, 1..=1, ())?;
        let mgr: manager::ExtImageCopyCaptureManagerV1 = globals.bind(&q, 1..=1, ())?;
        let shm = globals.bind(&q, 1..=1, ())?;
        for g in globals.contents().clone_list() {
            if g.interface == "wl_output" && g.version >= 4 {
                state.outputs.entry(g.name).or_default().output =
                    Some(globals.registry().bind(g.name, 4, &q, g.name));
            }
        }
        queue.roundtrip(&mut state)?;
        for (id, o) in &mut state.outputs {
            if names.contains(&o.name) {
                let src = sources.create_source(o.output.as_ref().unwrap(), &q, ());
                o.session = Some(mgr.create_session(&src, manager::Options::empty(), &q, *id));
                src.destroy();
            }
        }
        ensure!(
            names.iter().all(|n| state
                .outputs
                .values()
                .any(|o| o.session.is_some() && &o.name == n)),
            "unable to match capture outputs by connector name"
        );
        sources.destroy();
        mgr.destroy();
        conn.flush()?;
        Ok(Self {
            conn,
            queue,
            state,
            shm,
        })
    }
    fn tick(&mut self) -> Result<()> {
        use rustix::event::{PollFd, PollFlags, Timespec, poll};
        if let Some(read) = self.queue.prepare_read() {
            let mut fds = [PollFd::new(&self.conn, PollFlags::IN)];
            if poll(
                &mut fds,
                Some(&Timespec {
                    tv_sec: 0,
                    tv_nsec: 0,
                }),
            )? > 0
            {
                read.read()?;
            }
        }
        self.queue.dispatch_pending(&mut self.state)?;
        if let Some(e) = self.state.error.take() {
            anyhow::bail!("{e}");
        }
        let q = self.queue.handle();
        for (id, o) in &mut self.state.outputs {
            o.resize()?;
            if o.busy || o.stopped {
                continue;
            }
            let (Some(session), Some(spec)) = (&o.session, &o.constraints) else {
                continue;
            };
            if o.buffer.as_ref().is_none_or(|b| &b.spec != spec) {
                o.buffer = Some(Buffer::new(spec, &self.shm, &q)?);
            }
            let b = o.buffer.as_mut().unwrap();
            let f = session.create_frame(&q, *id);
            f.attach_buffer(&b.wl);
            if b.fresh {
                f.damage_buffer(0, 0, spec.width as i32, spec.height as i32);
                b.fresh = false;
            }
            f.capture();
            o.busy = true;
        }
        self.conn.flush()?;
        Ok(())
    }
}
impl Dispatch<wl_registry::WlRegistry, GlobalListContents> for State {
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
impl Dispatch<wl_output::WlOutput, u32> for State {
    fn event(
        s: &mut Self,
        _: &wl_output::WlOutput,
        e: wl_output::Event,
        id: &u32,
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        if let wl_output::Event::Name { name } = e {
            s.outputs.entry(*id).or_default().name = name;
        }
    }
}
impl Dispatch<session::ExtImageCopyCaptureSessionV1, u32> for State {
    fn event(
        s: &mut Self,
        _: &session::ExtImageCopyCaptureSessionV1,
        e: session::Event,
        id: &u32,
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        let o = s.outputs.get_mut(id).unwrap();
        match e {
            session::Event::BufferSize { width, height } => {
                o.pending.width = width;
                o.pending.height = height;
            }
            session::Event::ShmFormat {
                format: WEnum::Value(f),
            } if matches!(
                f,
                Format::Rgb888
                    | Format::Bgr888
                    | Format::Argb8888
                    | Format::Xrgb8888
                    | Format::Abgr8888
                    | Format::Xbgr8888
                    | Format::Argb2101010
                    | Format::Xrgb2101010
                    | Format::Abgr2101010
                    | Format::Xbgr2101010
            ) =>
            {
                o.pending.format.get_or_insert(f);
            }
            session::Event::Done => o.constraints = Some(std::mem::take(&mut o.pending)),
            session::Event::Stopped => {
                o.stopped = true;
            }
            _ => (),
        }
    }
}
impl Dispatch<frame::ExtImageCopyCaptureFrameV1, u32> for State {
    fn event(
        s: &mut Self,
        f: &frame::ExtImageCopyCaptureFrameV1,
        e: frame::Event,
        id: &u32,
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        let o = s.outputs.get_mut(id).unwrap();
        match e {
            frame::Event::Transform {
                transform: WEnum::Value(t),
            } => o.transform = t as u32,
            frame::Event::Ready => {
                f.destroy();
                o.busy = false;
                match o.buffer.as_ref().unwrap().image() {
                    Ok(p) => {
                        o.native = Some(p);
                        o.rendered_size = None;
                    }
                    Err(e) => s.error = Some(e.to_string()),
                }
            }
            frame::Event::Failed { reason } => {
                f.destroy();
                o.busy = false;
                o.buffer = None;
                if !matches!(
                    reason,
                    WEnum::Value(
                        frame::FailureReason::BufferConstraints | frame::FailureReason::Stopped
                    )
                ) {
                    s.error = Some(format!("capture failed on {}: {reason:?}", o.name));
                }
            }
            _ => (),
        }
    }
}
wayland_client::delegate_noop!(State:ignore sources::ExtOutputImageCaptureSourceManagerV1);
wayland_client::delegate_noop!(State:ignore source::ExtImageCaptureSourceV1);
wayland_client::delegate_noop!(State:ignore manager::ExtImageCopyCaptureManagerV1);
wayland_client::delegate_noop!(State:ignore wl_shm::WlShm);
wayland_client::delegate_noop!(State:ignore wl_shm_pool::WlShmPool);
wayland_client::delegate_noop!(State:ignore wl_buffer::WlBuffer);

pub fn toggle(state: &Arc<Mutex<WdState>>, button: &gtk::CheckButton, focused: bool) {
    let mut s = state.lock().unwrap();
    s.capture_generation += 1;
    let generation = s.capture_generation;
    s.capture = button.is_active();
    if !s.capture {
        s.thumbnails.clear();
    }
    if let Some(area) = &s.canvas {
        area.queue_draw();
    }
    if !s.capture || !focused {
        return;
    }
    drop(s);
    let weak = Arc::downgrade(state);
    let button = button.downgrade();
    let mut stream = None;
    let mut previous = Vec::new();
    glib::timeout_add_local(Duration::from_millis(150), move || {
        let Some(state) = weak.upgrade() else {
            return glib::ControlFlow::Break;
        };
        let s = state.lock().unwrap();
        if generation != s.capture_generation {
            return glib::ControlFlow::Break;
        }
        let names: Vec<_> = s
            .heads
            .iter()
            .filter(|h| h.enabled)
            .map(|h| h.name.clone())
            .collect();
        let scale = s.canvas.as_ref().map_or(1, |c| c.scale_factor()) as f32;
        let sizes: BTreeMap<_, _> = s
            .render
            .heads
            .iter()
            .filter_map(|r| {
                Some((
                    s.heads.get(r.head_index)?.name.clone(),
                    (
                        ((r.x2 - r.x1) * scale).round() as i32,
                        ((r.y2 - r.y1) * scale).round() as i32,
                    ),
                ))
            })
            .collect();
        drop(s);
        let result = (|| -> Result<()> {
            if previous != names || stream.is_none() {
                stream = Some(Stream::open(&names)?);
                previous = names;
            }
            let stream = stream.as_mut().unwrap();
            for o in stream.state.outputs.values_mut() {
                o.target = sizes.get(&o.name).copied();
            }
            stream.tick()?;
            let mut s = state.lock().unwrap();
            s.thumbnails.retain(|name, _| previous.contains(name));
            let mut dirty = false;
            for o in stream.state.outputs.values_mut() {
                if let Some(pic) = o.image.take() {
                    s.thumbnails.insert(o.name.clone(), pic);
                    dirty = true;
                }
            }
            if dirty && let Some(canvas) = &s.canvas {
                canvas.queue_draw();
            }
            Ok(())
        })();
        if let Err(e) = result {
            tracing::warn!("Native capture: {e:#}");
            if let Some(btn) = button.upgrade() {
                btn.set_active(false);
            }
            update::show_error(&state, &format!("Cannot show screen contents: {e:#}"));
            return glib::ControlFlow::Break;
        }
        glib::ControlFlow::Continue
    });
}

#[test]
#[ignore = "requires grim and a static asymmetric portrait desktop; compares in memory"]
fn portrait_matches_reference() {
    let name = std::env::var("WDISPLAYS_TEST_OUTPUT").unwrap();
    let mut stream = Stream::open(std::slice::from_ref(&name)).unwrap();
    for o in stream.state.outputs.values_mut() {
        o.target = Some((96, 160));
    }
    let pic = (0..100)
        .find_map(|_| {
            stream.tick().unwrap();
            std::thread::sleep(Duration::from_millis(20));
            stream
                .state
                .outputs
                .values_mut()
                .find_map(|o| o.image.take())
        })
        .unwrap();
    let reference = std::process::Command::new("grim")
        .args(["-o", &name, "-s", "0.2", "-t", "ppm", "-"])
        .output()
        .unwrap();
    assert!(reference.status.success());
    let loader = gtk::gdk_pixbuf::PixbufLoader::with_type("pnm").unwrap();
    loader.write(&reference.stdout).unwrap();
    loader.close().unwrap();
    let target = loader
        .pixbuf()
        .unwrap()
        .scale_simple(96, 160, InterpType::Bilinear)
        .unwrap();
    let distance = |p: &Pixbuf| {
        p.read_pixel_bytes()
            .iter()
            .zip(target.read_pixel_bytes().iter())
            .map(|(a, b)| u64::from(a.abs_diff(*b)))
            .sum::<u64>()
    };
    let correct = distance(&pic);
    for other in [
        pic.flip(true).unwrap(),
        pic.flip(false).unwrap(),
        pic.rotate_simple(PixbufRotation::Upsidedown).unwrap(),
    ] {
        assert!(
            correct < distance(&other),
            "orientation mismatch: {correct} vs {}",
            distance(&other)
        );
    }
}

#[test]
#[ignore = "requires a Wayland compositor with accessible image capture sources"]
fn receive_native_thumbnails() {
    let names: Vec<_> = crate::compositor::snapshot()
        .unwrap()
        .into_iter()
        .filter(|h| h.enabled)
        .map(|h| h.name)
        .collect();
    assert!(!names.is_empty());
    let mut stream = Stream::open(&names).unwrap();
    for o in stream.state.outputs.values_mut() {
        o.target = Some((317, 193));
    }
    for _ in 0..100 {
        stream.tick().unwrap();
        if names.iter().all(|n| {
            stream.state.outputs.values().any(|o| {
                &o.name == n
                    && o.image
                        .as_ref()
                        .is_some_and(|p| (p.width(), p.height()) == (317, 193))
            })
        }) {
            return;
        }
        std::thread::sleep(Duration::from_millis(30));
    }
    panic!("did not receive all native output thumbnails");
}
