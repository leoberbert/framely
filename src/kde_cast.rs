//! KDE Plasma's own screencast protocol (`zkde_screencast_unstable_v1`): KWin hands the app a
//! PipeWire node for a region of the screen, with no permission dialog. It is a KDE
//! implementation detail; versions of Plasma that restrict it only offer it to programs whose
//! `.desktop` file lists it in `X-KDE-Wayland-Interfaces` (`packaging/framely.desktop` does).

use std::time::{Duration, Instant};
use wayland_client::globals::{registry_queue_init, GlobalListContents};
use wayland_client::protocol::wl_registry::WlRegistry;
use wayland_client::{Connection, Dispatch, EventQueue, QueueHandle};

#[allow(non_upper_case_globals, non_camel_case_types, clippy::all)]
mod proto {
    use wayland_client;
    use wayland_client::protocol::*;
    pub mod __interfaces {
        use wayland_client::protocol::__interfaces::*;
        wayland_scanner::generate_interfaces!("protocols/zkde-screencast-unstable-v1.xml");
    }
    use self::__interfaces::*;
    wayland_scanner::generate_client_code!("protocols/zkde-screencast-unstable-v1.xml");
}
use proto::zkde_screencast_stream_unstable_v1::{Event, ZkdeScreencastStreamUnstableV1};
use proto::zkde_screencast_unstable_v1::ZkdeScreencastUnstableV1;

const POINTER_EMBEDDED: u32 = 2;

#[derive(Default)]
struct State {
    node: Option<u32>,
    error: Option<String>,
}

impl Dispatch<WlRegistry, GlobalListContents> for State {
    fn event(
        _: &mut Self,
        _: &WlRegistry,
        _: <WlRegistry as wayland_client::Proxy>::Event,
        _: &GlobalListContents,
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}

wayland_client::delegate_noop!(State: ignore ZkdeScreencastUnstableV1);

impl Dispatch<ZkdeScreencastStreamUnstableV1, ()> for State {
    fn event(
        state: &mut Self,
        _: &ZkdeScreencastStreamUnstableV1,
        event: Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        match event {
            Event::Created { node } => state.node = Some(node),
            Event::Failed { error } => state.error = Some(error),
            Event::Closed => state.error = Some("fluxo encerrado pelo KWin".into()),
            _ => {}
        }
    }
}

/// Whether KWin offers the protocol to this program (it hides it from programs whose `.desktop`
/// file does not declare it).
pub fn allowed() -> bool {
    let Ok(conn) = Connection::connect_to_env() else {
        return false;
    };
    registry_queue_init::<State>(&conn).is_ok_and(|(globals, _)| {
        globals.contents().with_list(|list| {
            list.iter()
                .any(|g| g.interface == "zkde_screencast_unstable_v1")
        })
    })
}

/// A live KWin stream; the PipeWire node exists while this is alive.
pub struct KdeCast {
    pub node: u32,
    conn: Connection,
    _queue: EventQueue<State>,
    cast: ZkdeScreencastUnstableV1,
    stream: ZkdeScreencastStreamUnstableV1,
}

impl KdeCast {
    /// Asks KWin for a stream of the logical region `(x, y, w, h)` at scale 1: the frames then
    /// have exactly `w`x`h` pixels, however the screen is scaled.
    pub fn open((x, y, w, h): (i32, i32, i32, i32)) -> Result<KdeCast, String> {
        let err = |e: &dyn std::fmt::Display| format!("Captura nativa do KDE: {e}");
        let conn = Connection::connect_to_env().map_err(|e| err(&e))?;
        let (globals, mut queue) = registry_queue_init::<State>(&conn).map_err(|e| err(&e))?;
        let qh = queue.handle();
        // version 3 added `stream_region`; 6 only deprecates `created`
        let cast: ZkdeScreencastUnstableV1 = globals
            .bind(&qh, 3..=5, ())
            .map_err(|_| err(&"o KWin não liberou o protocolo para este programa"))?;
        let stream = cast.stream_region(x, y, w as u32, h as u32, 1.0, POINTER_EMBEDDED, &qh, ());

        let mut state = State::default();
        let end = Instant::now() + Duration::from_secs(5);
        while state.node.is_none() && state.error.is_none() {
            queue.dispatch_pending(&mut state).map_err(|e| err(&e))?;
            if state.node.is_some() || state.error.is_some() {
                break;
            }
            conn.flush().map_err(|e| err(&e))?;
            let left = end.saturating_duration_since(Instant::now());
            if left.is_zero() {
                return Err(err(&"o KWin não respondeu"));
            }
            if let Some(guard) = queue.prepare_read() {
                let mut p = libc::pollfd {
                    fd: std::os::fd::AsRawFd::as_raw_fd(&guard.connection_fd()),
                    events: libc::POLLIN,
                    revents: 0,
                };
                // SAFETY: one valid pollfd; the descriptor outlives the call.
                let ready = unsafe { libc::poll(&mut p, 1, left.as_millis() as i32) };
                if ready > 0 {
                    guard.read().map_err(|e| err(&e))?;
                }
            }
        }
        if let Some(e) = state.error {
            return Err(err(&e));
        }
        let node = state.node.ok_or_else(|| err(&"sem fluxo de vídeo"))?;
        Ok(KdeCast {
            node,
            conn,
            _queue: queue,
            cast,
            stream,
        })
    }
}

impl Drop for KdeCast {
    fn drop(&mut self) {
        self.stream.close();
        self.cast.destroy();
        let _ = self.conn.flush();
    }
}
