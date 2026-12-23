//! Scrolling capture on Wayland, spoken directly to the compositor: a virtual pointer
//! (wlr-virtual-pointer) turns the wheel, wlr-screencopy grabs the region, and a layer-shell strip
//! shows the progress and holds the keyboard so Esc and Space reach us instead of the scrolled
//! window. Dropping the session closes the connection, which removes all three.

use crate::img::Shot;
use crate::scroll::Target;
use crate::win::{self, Rect4};
use std::fs::File;
use std::os::fd::{AsFd, AsRawFd, FromRawFd};
use std::os::unix::fs::FileExt;
use std::time::{Duration, Instant};
use wayland_client::backend::WaylandError;
use wayland_client::globals::{registry_queue_init, GlobalList, GlobalListContents};
use wayland_client::protocol::{
    wl_buffer::WlBuffer,
    wl_compositor::WlCompositor,
    wl_keyboard::{self, WlKeyboard},
    wl_output::{self, WlOutput},
    wl_pointer::{self, WlPointer},
    wl_region::WlRegion,
    wl_registry::WlRegistry,
    wl_seat::WlSeat,
    wl_shm::{self, WlShm},
    wl_shm_pool::WlShmPool,
    wl_surface::WlSurface,
};
use wayland_client::{delegate_noop, Connection, Dispatch, EventQueue, Proxy, QueueHandle, WEnum};
use wayland_protocols::xdg::xdg_output::zv1::client::{
    zxdg_output_manager_v1::ZxdgOutputManagerV1,
    zxdg_output_v1::{self, ZxdgOutputV1},
};
use wayland_protocols_wlr::layer_shell::v1::client::{
    zwlr_layer_shell_v1::{Layer, ZwlrLayerShellV1},
    zwlr_layer_surface_v1::{self, Anchor, KeyboardInteractivity, ZwlrLayerSurfaceV1},
};
use wayland_protocols_wlr::screencopy::v1::client::{
    zwlr_screencopy_frame_v1::{self, ZwlrScreencopyFrameV1},
    zwlr_screencopy_manager_v1::ZwlrScreencopyManagerV1,
};
use wayland_protocols_wlr::virtual_pointer::v1::client::{
    zwlr_virtual_pointer_manager_v1::ZwlrVirtualPointerManagerV1,
    zwlr_virtual_pointer_v1::ZwlrVirtualPointerV1,
};

/// evdev key codes, as `wl_keyboard` reports them.
const KEY_ESC: u32 = 1;
const KEY_SPACE: u32 = 57;
const REPLY: Duration = Duration::from_secs(3);
const NOTICE: (i32, i32) = (400, 30);
const NOTICE_GAP: i32 = 6;

struct Output {
    proxy: WlOutput,
    /// Position and size in the compositor's logical space.
    rect: Rect4,
    transform: WEnum<wl_output::Transform>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct Layout {
    format: WEnum<wl_shm::Format>,
    w: u32,
    h: u32,
    stride: u32,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Copy {
    Pending,
    Ready,
    Failed,
}

struct State {
    outputs: Vec<Output>,
    layout: Option<Layout>,
    y_invert: bool,
    copy: Copy,
    configured: bool,
    stop: bool,
    /// Where the pointer entered the probe surface.
    pointer: Option<(f64, f64)>,
}

/// Shared memory both sides see; read and written through the file, so nothing is mapped here.
struct Buffer {
    file: File,
    proxy: WlBuffer,
}

impl Buffer {
    fn new(shm: &WlShm, qh: &QueueHandle<State>, l: Layout) -> Result<Buffer, String> {
        let WEnum::Value(format) = l.format else {
            return Err("Formato de pixel desconhecido na captura do Wayland".into());
        };
        let size = l.stride as u64 * l.h as u64;
        let pool_size = i32::try_from(size).map_err(|_| "Captura grande demais".to_string())?;
        // SAFETY: the name is a valid C string; a non-negative result is a new fd we own.
        let file = unsafe {
            let fd = libc::memfd_create(c"framely".as_ptr(), libc::MFD_CLOEXEC);
            if fd < 0 {
                return Err(std::io::Error::last_os_error().to_string());
            }
            File::from_raw_fd(fd)
        };
        file.set_len(size).map_err(|e| e.to_string())?;
        let pool = shm.create_pool(file.as_fd(), pool_size, qh, ());
        let proxy = pool.create_buffer(0, l.w as i32, l.h as i32, l.stride as i32, format, qh, ());
        pool.destroy();
        Ok(Buffer { file, proxy })
    }
}

impl Drop for Buffer {
    fn drop(&mut self) {
        self.proxy.destroy();
    }
}

pub struct Session {
    queue: EventQueue<State>,
    state: State,
    shm: WlShm,
    screencopy: ZwlrScreencopyManagerV1,
    pointer: ZwlrVirtualPointerV1,
    surface: WlSurface,
    /// The strip has room outside the captured region; otherwise it stays transparent.
    notice_visible: bool,
    notice: Option<Buffer>,
    target: Option<(Layout, Buffer)>,
    output: WlOutput,
    output_size: (i32, i32),
    transform: WEnum<wl_output::Transform>,
    /// Region to capture, relative to the output, in logical pixels.
    rect: Rect4,
    /// The output's offset in the whole layout and the size of that layout.
    layout: Rect4,
    /// Where the wheel turns, relative to the output.
    at: (i32, i32),
    started: Instant,
}

fn lost(e: impl std::fmt::Display) -> String {
    format!("A conexão com o compositor Wayland falhou: {e}")
}

fn bind<I>(
    globals: &GlobalList,
    qh: &QueueHandle<State>,
    versions: std::ops::RangeInclusive<u32>,
) -> Result<I, String>
where
    I: Proxy + 'static,
    State: Dispatch<I, ()>,
{
    globals.bind(qh, versions, ()).map_err(|_| {
        let why = if win::in_flatpak() {
            "o Flatpak costuma bloquear esse acesso; use o pacote nativo ou o AppImage"
        } else {
            "é preciso um compositor como niri, sway ou Hyprland; GNOME e KDE não são suportados"
        };
        format!(
            "Captura rolável indisponível: o compositor não oferece {} ({why})",
            I::interface().name
        )
    })
}

/// Where the notice strip fits on the output without covering the captured region.
fn notice_spot(rect: Rect4, out: (i32, i32)) -> Option<(i32, i32)> {
    let (x, y, w, h) = rect;
    let (nw, nh) = NOTICE;
    let cx = (x + (w - nw) / 2).clamp(0, (out.0 - nw).max(0));
    let cy = (y + (h - nh) / 2).clamp(0, (out.1 - nh).max(0));
    [
        (cx, y + h + NOTICE_GAP),
        (cx, y - NOTICE_GAP - nh),
        (x + w + NOTICE_GAP, cy),
        (x - NOTICE_GAP - nw, cy),
    ]
    .into_iter()
    .find(|(nx, ny)| *nx >= 0 && *ny >= 0 && nx + nw <= out.0 && ny + nh <= out.1)
}

/// Frames arrive in the output's own orientation: undo its (counter-clockwise) transform.
fn upright(shot: Shot, transform: WEnum<wl_output::Transform>) -> Shot {
    use wl_output::Transform::*;
    let WEnum::Value(t) = transform else {
        return shot;
    };
    let shot = match t {
        _90 | Flipped90 => shot.rotate90(true),
        _180 | Flipped180 => shot.rotate90(true).rotate90(true),
        _270 | Flipped270 => shot.rotate90(false),
        _ => shot,
    };
    match t {
        Flipped | Flipped90 | Flipped180 | Flipped270 => shot.flip(true),
        _ => shot,
    }
}

fn intersect(a: Rect4, b: Rect4) -> Rect4 {
    let (x, y) = (a.0.max(b.0), a.1.max(b.1));
    (
        x,
        y,
        ((a.0 + a.2).min(b.0 + b.2) - x).max(0),
        ((a.1 + a.3).min(b.1 + b.3) - y).max(0),
    )
}

impl Session {
    /// `rect` is in the X11 screen space the selection overlay uses.
    pub fn open(rect: Rect4) -> Result<Session, String> {
        let conn = Connection::connect_to_env().map_err(lost)?;
        let (globals, mut queue) = registry_queue_init::<State>(&conn).map_err(lost)?;
        let qh = queue.handle();
        let pointers: ZwlrVirtualPointerManagerV1 = bind(&globals, &qh, 1..=1)?;
        let screencopy: ZwlrScreencopyManagerV1 = bind(&globals, &qh, 1..=1)?;
        let layers: ZwlrLayerShellV1 = bind(&globals, &qh, 1..=1)?;
        let xdg_outputs: ZxdgOutputManagerV1 = bind(&globals, &qh, 1..=3)?;
        let compositor: WlCompositor = bind(&globals, &qh, 1..=4)?;
        let shm: WlShm = bind(&globals, &qh, 1..=1)?;
        let seat: WlSeat = bind(&globals, &qh, 1..=1)?;

        let mut state = State {
            outputs: Vec::new(),
            layout: None,
            y_invert: false,
            copy: Copy::Pending,
            configured: false,
            stop: false,
            pointer: None,
        };
        for g in globals.contents().clone_list() {
            if g.interface == WlOutput::interface().name {
                let i = state.outputs.len();
                let proxy: WlOutput = globals.registry().bind(g.name, g.version.min(2), &qh, i);
                xdg_outputs.get_xdg_output(&proxy, &qh, i);
                state.outputs.push(Output {
                    proxy,
                    rect: (0, 0, 0, 0),
                    transform: WEnum::Value(wl_output::Transform::Normal),
                });
            }
        }
        queue.roundtrip(&mut state).map_err(lost)?;

        // XWayland may scale its screen; map the region proportionally to the logical layout.
        let outs = || state.outputs.iter().map(|o| o.rect);
        let (l, t) = (
            outs().map(|r| r.0).min().unwrap_or(0),
            outs().map(|r| r.1).min().unwrap_or(0),
        );
        let (r, b) = (
            outs().map(|r| r.0 + r.2).max().unwrap_or(0),
            outs().map(|r| r.1 + r.3).max().unwrap_or(0),
        );
        let v = win::virtual_screen();
        let map = |p: i32, from: i32, size: i32, to: i32, to_size: i32| {
            to + ((p - from) as f64 * to_size as f64 / size.max(1) as f64).round() as i32
        };
        let (x0, y0) = (
            map(rect.0, v.0, v.2, l, r - l),
            map(rect.1, v.1, v.3, t, b - t),
        );
        let (x1, y1) = (
            map(rect.0 + rect.2, v.0, v.2, l, r - l),
            map(rect.1 + rect.3, v.1, v.3, t, b - t),
        );
        let wanted = (x0, y0, x1 - x0, y1 - y0);
        let (part, output) = state
            .outputs
            .iter()
            .map(|o| (intersect(wanted, o.rect), o))
            .max_by_key(|(p, _)| p.2 as i64 * p.3 as i64)
            .filter(|(p, _)| p.2 > 0 && p.3 > 0)
            .ok_or("A área escolhida está fora da tela")?;
        let transform = output.transform;
        let rect = (
            part.0 - output.rect.0,
            part.1 - output.rect.1,
            part.2,
            part.3,
        );
        let output_size = (output.rect.2, output.rect.3);
        let output = output.proxy.clone();

        // Not tied to the output: niri would turn the positions with a rotated one.
        let pointer = pointers.create_virtual_pointer(Some(&seat), &qh, ());
        let layout = (part.0 - rect.0 - l, part.1 - rect.1 - t, r - l, b - t);
        seat.get_keyboard(&qh, ());

        let surface = compositor.create_surface(&qh, ());
        // Clicks and the wheel go through the strip.
        let nothing = compositor.create_region(&qh, ());
        surface.set_input_region(Some(&nothing));
        nothing.destroy();
        let layer = layers.get_layer_surface(
            &surface,
            Some(&output),
            Layer::Overlay,
            "framely-scroll".into(),
            &qh,
            (),
        );
        let spot = notice_spot(rect, output_size);
        let at = spot.unwrap_or((0, 0));
        layer.set_size(NOTICE.0 as u32, NOTICE.1 as u32);
        layer.set_anchor(Anchor::Top | Anchor::Left);
        layer.set_margin(at.1, 0, 0, at.0);
        layer.set_exclusive_zone(-1);
        layer.set_keyboard_interactivity(KeyboardInteractivity::Exclusive);
        surface.commit();

        let mut s = Session {
            queue,
            state,
            shm,
            screencopy,
            pointer,
            surface,
            notice_visible: spot.is_some(),
            notice: None,
            target: None,
            output,
            output_size,
            transform,
            rect,
            layout,
            at: (rect.0 + rect.2 / 2, rect.1 + rect.3 / 2),
            started: Instant::now(),
        };
        s.until("o aviso na tela", |st| st.configured || st.stop)?;
        s.set_text("Rolando… Esc ou Espaço para parar")?;
        s.find_pointer(&layers, &compositor, &seat)?;
        s.place_pointer();
        s.flush()?;
        Ok(s)
    }

    fn flush(&self) -> Result<(), String> {
        self.queue.flush().map_err(lost)
    }

    /// Handle compositor events, waiting at most `timeout` for new ones.
    fn pump(&mut self, timeout: Duration) -> Result<(), String> {
        if self.queue.dispatch_pending(&mut self.state).map_err(lost)? > 0 {
            return Ok(());
        }
        self.flush()?;
        if let Some(guard) = self.queue.prepare_read() {
            let mut p = libc::pollfd {
                fd: guard.connection_fd().as_raw_fd(),
                events: libc::POLLIN,
                revents: 0,
            };
            // SAFETY: one valid pollfd whose descriptor the guard keeps open.
            if unsafe { libc::poll(&mut p, 1, timeout.as_millis() as i32) } > 0 {
                match guard.read() {
                    Err(WaylandError::Io(e)) if e.kind() == std::io::ErrorKind::WouldBlock => {}
                    r => {
                        r.map_err(lost)?;
                    }
                }
            }
        }
        self.queue
            .dispatch_pending(&mut self.state)
            .map(|_| ())
            .map_err(lost)
    }

    fn until(&mut self, what: &str, ready: impl Fn(&State) -> bool) -> Result<(), String> {
        let end = Instant::now() + REPLY;
        while !ready(&self.state) {
            let now = Instant::now();
            if now >= end {
                return Err(format!("O compositor não respondeu ({what})"));
            }
            self.pump(end - now)?;
        }
        Ok(())
    }

    fn time(&self) -> u32 {
        self.started.elapsed().as_millis() as u32
    }

    /// Wayland tells the pointer position only to the surface under it: cover the output with a
    /// transparent one for a moment. The user clicked on the part to scroll, so stay there.
    fn find_pointer(
        &mut self,
        layers: &ZwlrLayerShellV1,
        compositor: &WlCompositor,
        seat: &WlSeat,
    ) -> Result<(), String> {
        let qh = self.queue.handle();
        seat.get_pointer(&qh, ());
        let surface = compositor.create_surface(&qh, ());
        let layer = layers.get_layer_surface(
            &surface,
            Some(&self.output),
            Layer::Overlay,
            "framely-pointer".into(),
            &qh,
            (),
        );
        let (w, h) = self.output_size;
        layer.set_size(w as u32, h as u32);
        layer.set_exclusive_zone(-1);
        surface.commit();
        self.state.configured = false;
        self.until("a posição do ponteiro", |s| s.configured || s.stop)?;
        let layout = Layout {
            format: WEnum::Value(wl_shm::Format::Argb8888),
            w: w as u32,
            h: h as u32,
            stride: w as u32 * 4,
        };
        // a new memfd reads as zeros: fully transparent
        let buffer = Buffer::new(&self.shm, &qh, layout)?;
        surface.attach(Some(&buffer.proxy), 0, 0);
        surface.damage(0, 0, w, h);
        surface.commit();
        let end = Instant::now() + Duration::from_millis(400);
        while self.state.pointer.is_none() && Instant::now() < end {
            self.pump(Duration::from_millis(20))?;
        }
        layer.destroy();
        surface.destroy();
        if let Some((px, py)) = self.state.pointer {
            let (px, py) = (px as i32, py as i32);
            let (x, y, w, h) = self.rect;
            if px >= x && py >= y && px < x + w && py < y + h {
                self.at = (px, py);
            }
        }
        self.flush()
    }

    fn place_pointer(&self) {
        self.pointer.motion_absolute(
            self.time(),
            (self.layout.0 + self.at.0) as u32,
            (self.layout.1 + self.at.1) as u32,
            self.layout.2 as u32,
            self.layout.3 as u32,
        );
        self.pointer.frame();
    }
}

impl Target for Session {
    fn frame(&mut self) -> Result<Shot, String> {
        self.state.layout = None;
        self.state.copy = Copy::Pending;
        self.state.y_invert = false;
        let qh = self.queue.handle();
        let (x, y, w, h) = self.rect;
        let frame = self
            .screencopy
            .capture_output_region(0, &self.output, x, y, w, h, &qh, ());
        self.until("captura", |s| s.layout.is_some() || s.copy == Copy::Failed)?;
        let layout = self
            .state
            .layout
            .ok_or("O compositor recusou a captura da região")?;
        if self.target.as_ref().is_none_or(|(l, _)| *l != layout) {
            self.target = Some((layout, Buffer::new(&self.shm, &qh, layout)?));
        }
        let Some((_, buffer)) = &self.target else {
            unreachable!("the buffer was just created")
        };
        frame.copy(&buffer.proxy);
        self.until("captura", |s| s.copy != Copy::Pending)?;
        frame.destroy();
        if self.state.copy == Copy::Failed {
            return Err("O compositor não conseguiu capturar a região".into());
        }
        use wl_shm::Format::*;
        let bgr = match layout.format {
            WEnum::Value(Argb8888 | Xrgb8888) => true,
            WEnum::Value(Abgr8888 | Xbgr8888) => false,
            f => return Err(format!("Formato de pixel não suportado na captura: {f:?}")),
        };
        let mut shot = Shot::new(layout.w, layout.h);
        let row = layout.w as usize * 4;
        let Some((_, buffer)) = &self.target else {
            unreachable!("the buffer was just created")
        };
        for (i, line) in shot.rgba.chunks_exact_mut(row).enumerate() {
            let src = if self.state.y_invert {
                layout.h as usize - 1 - i
            } else {
                i
            };
            buffer
                .file
                .read_exact_at(line, src as u64 * layout.stride as u64)
                .map_err(|e| e.to_string())?;
            for p in line.chunks_exact_mut(4) {
                if bgr {
                    p.swap(0, 2);
                }
                p[3] = 255;
            }
        }
        Ok(upright(shot, self.transform))
    }

    fn wheel(&mut self, notches: i32) -> Result<(), String> {
        // The physical mouse moves the same pointer: put it back over the region first.
        self.place_pointer();
        let step = notches.signum();
        for _ in 0..notches.abs() {
            self.pointer.axis_discrete(
                self.time(),
                wl_pointer::Axis::VerticalScroll,
                15.0 * step as f64,
                step,
            );
            self.pointer.axis_source(wl_pointer::AxisSource::Wheel);
            self.pointer.frame();
        }
        self.flush()
    }

    fn wait(&mut self, time: Duration) -> Result<(), String> {
        let end = Instant::now() + time;
        while let Some(left) = end.checked_duration_since(Instant::now()) {
            // poll counts whole milliseconds; do not spin through the last fraction
            self.pump(left.max(Duration::from_millis(1)))?;
        }
        Ok(())
    }

    fn stopped(&mut self) -> bool {
        self.state.stop
    }

    fn set_text(&mut self, text: &str) -> Result<(), String> {
        let (w, h) = (NOTICE.0 as u32, NOTICE.1 as u32);
        let strip = self
            .notice_visible
            .then(|| win::render_text(text, 14, [236, 240, 244], [27, 30, 36], 6, w))
            .flatten();
        let mut data = vec![0u8; (w * h * 4) as usize];
        if let Some(s) = strip {
            for (i, d) in data.chunks_exact_mut(4).enumerate() {
                let (x, y) = (i as u32 % w, i as u32 / w);
                let p = s.px(x, y.min(s.h - 1));
                d.copy_from_slice(&[p[2], p[1], p[0], 255]);
            }
        }
        let layout = Layout {
            format: WEnum::Value(wl_shm::Format::Argb8888),
            w,
            h,
            stride: w * 4,
        };
        let buffer = Buffer::new(&self.shm, &self.queue.handle(), layout)?;
        buffer
            .file
            .write_all_at(&data, 0)
            .map_err(|e| e.to_string())?;
        self.surface.attach(Some(&buffer.proxy), 0, 0);
        self.surface.damage(0, 0, w as i32, h as i32);
        self.surface.commit();
        self.notice = Some(buffer);
        self.flush()
    }
}

// ---------------------------------------------------------------- events

impl Dispatch<WlRegistry, GlobalListContents> for State {
    fn event(
        _: &mut Self,
        _: &WlRegistry,
        _: <WlRegistry as Proxy>::Event,
        _: &GlobalListContents,
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}

impl Dispatch<WlOutput, usize> for State {
    fn event(
        s: &mut Self,
        _: &WlOutput,
        event: wl_output::Event,
        i: &usize,
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        if let wl_output::Event::Geometry { transform, .. } = event {
            s.outputs[*i].transform = transform;
        }
    }
}

impl Dispatch<ZxdgOutputV1, usize> for State {
    fn event(
        s: &mut Self,
        _: &ZxdgOutputV1,
        event: zxdg_output_v1::Event,
        i: &usize,
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        let r = &mut s.outputs[*i].rect;
        match event {
            zxdg_output_v1::Event::LogicalPosition { x, y } => (r.0, r.1) = (x, y),
            zxdg_output_v1::Event::LogicalSize { width, height } => (r.2, r.3) = (width, height),
            _ => {}
        }
    }
}

impl Dispatch<ZwlrScreencopyFrameV1, ()> for State {
    fn event(
        s: &mut Self,
        _: &ZwlrScreencopyFrameV1,
        event: zwlr_screencopy_frame_v1::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        use zwlr_screencopy_frame_v1::{Event, Flags};
        match event {
            Event::Buffer {
                format,
                width,
                height,
                stride,
            } => {
                s.layout = Some(Layout {
                    format,
                    w: width,
                    h: height,
                    stride,
                })
            }
            Event::Flags {
                flags: WEnum::Value(f),
            } => s.y_invert = f.contains(Flags::YInvert),
            Event::Ready { .. } => s.copy = Copy::Ready,
            Event::Failed => s.copy = Copy::Failed,
            _ => {}
        }
    }
}

impl Dispatch<ZwlrLayerSurfaceV1, ()> for State {
    fn event(
        s: &mut Self,
        layer: &ZwlrLayerSurfaceV1,
        event: zwlr_layer_surface_v1::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        match event {
            zwlr_layer_surface_v1::Event::Configure { serial, .. } => {
                layer.ack_configure(serial);
                s.configured = true;
            }
            zwlr_layer_surface_v1::Event::Closed => s.stop = true,
            _ => {}
        }
    }
}

impl Dispatch<WlPointer, ()> for State {
    fn event(
        s: &mut Self,
        _: &WlPointer,
        event: wl_pointer::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        if let wl_pointer::Event::Enter {
            surface_x,
            surface_y,
            ..
        } = event
        {
            s.pointer = Some((surface_x, surface_y));
        }
    }
}

impl Dispatch<WlKeyboard, ()> for State {
    fn event(
        s: &mut Self,
        _: &WlKeyboard,
        event: wl_keyboard::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        if let wl_keyboard::Event::Key {
            key: KEY_ESC | KEY_SPACE,
            state: WEnum::Value(wl_keyboard::KeyState::Pressed),
            ..
        } = event
        {
            s.stop = true;
        }
    }
}

delegate_noop!(State: ignore WlSeat);
delegate_noop!(State: ignore WlShm);
delegate_noop!(State: ignore WlBuffer);
delegate_noop!(State: ignore WlSurface);
delegate_noop!(State: WlCompositor);
delegate_noop!(State: WlRegion);
delegate_noop!(State: WlShmPool);
delegate_noop!(State: ZxdgOutputManagerV1);
delegate_noop!(State: ZwlrLayerShellV1);
delegate_noop!(State: ZwlrScreencopyManagerV1);
delegate_noop!(State: ZwlrVirtualPointerManagerV1);
delegate_noop!(State: ZwlrVirtualPointerV1);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn notice_never_covers_the_region() {
        let out = (1920, 1080);
        for rect in [
            (400, 100, 800, 600),
            (0, 0, 1920, 1000),
            (0, 60, 1920, 1020),
            (0, 0, 936, 1080),
            (984, 0, 936, 1080),
        ] {
            let (x, y) = notice_spot(rect, out).expect("there is room");
            let shared = intersect((x, y, NOTICE.0, NOTICE.1), rect);
            assert!(shared.2 == 0 || shared.3 == 0, "{rect:?}: {x},{y}");
        }
        assert_eq!(notice_spot((0, 0, 1920, 1080), out), None);
    }

    /// Scrolls whatever is under `FRAMELY_SCROLL_RECT` (x,y,w,h) on the running compositor and
    /// writes the picture to `FRAMELY_SCROLL_OUT`. Needs a compositor with the wlr protocols.
    #[test]
    #[ignore = "precisa de uma sessão Wayland com uma janela rolável"]
    fn real_scrolling_capture() {
        let rect = std::env::var("FRAMELY_SCROLL_RECT").expect("FRAMELY_SCROLL_RECT");
        let r: Vec<i32> = rect.split(',').map(|v| v.parse().unwrap()).collect();
        let shot = crate::scroll::capture((r[0], r[1], r[2], r[3]), 100)
            .expect("capture")
            .shot;
        println!("{}x{}", shot.w, shot.h);
        let png = crate::img::encode(&shot, crate::img::Format::Png, 90).unwrap();
        std::fs::write(std::env::var("FRAMELY_SCROLL_OUT").unwrap(), png).unwrap();
        assert!(shot.h > r[3] as u32, "nothing scrolled");
    }
}
