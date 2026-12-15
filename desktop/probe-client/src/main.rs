//! eqos-probe-client: proves that a Wayland client can show a window, framed
//! by the compositor, and receive a click.
//!
//! Opens one 640x400 window filled with a known colour through wl_shm and
//! xdg-shell, asks the compositor for its frame through xdg-decoration, then
//! waits for a pointer button press on it. Prints
//!
//!   EQUANTICOS_CLIENT_SHOWN size=640x400
//!   EQUANTICOS_CLIENT_CLICK button=272 x=320 y=200
//!
//! and exits 0 on the press, or prints EQUANTICOS_CLIENT_FAIL and exits 1.
//! With `--stay` it only shows the window and stays until it is killed or
//! closed, for a test that clicks on another window.
//!
//! When the compositor asks for another size (maximised, then restored), it
//! redraws at that size and prints EQUANTICOS_CLIENT_RESIZED size=WxH. When
//! the compositor asks it to close, it prints EQUANTICOS_CLIENT_CLOSED and
//! exits 0.
//! The colour is part of the boot test's contract (images/desktop/image.toml).

use std::{
    fs::File,
    io::Write,
    os::fd::AsFd,
    time::Duration,
};
use wayland_client::{
    Connection, Dispatch, QueueHandle, WEnum,
    globals::{GlobalListContents, registry_queue_init},
    protocol::{
        wl_buffer, wl_compositor, wl_pointer, wl_registry, wl_seat, wl_shm, wl_shm_pool, wl_surface,
    },
};
use wayland_protocols::xdg::{
    decoration::zv1::client::{zxdg_decoration_manager_v1, zxdg_toplevel_decoration_v1},
    shell::client::{xdg_surface, xdg_toplevel, xdg_wm_base},
};

const WIDTH: i32 = 640;
const HEIGHT: i32 = 400;
/// eQuantic green, opaque ARGB.
const COLOUR: u32 = 0xff80b85c;
/// How long to wait for the click before giving up.
const PATIENCE: Duration = Duration::from_secs(120);

struct Probe {
    /// A configure arrived and was acked: the client commits in answer.
    configured: bool,
    /// The size the last configure asked for; 0 leaves it to the client.
    asked: (i32, i32),
    /// The size drawn, once the window is shown.
    shown: Option<(i32, i32)>,
    pointer: (f64, f64),
    clicked: Option<u32>,
    closed: bool,
}

fn fail(why: &str) -> ! {
    println!("EQUANTICOS_CLIENT_FAIL {why}");
    std::process::exit(1);
}

fn main() {
    let stay = std::env::args().any(|a| a == "--stay");
    if !stay {
        std::thread::spawn(|| {
            std::thread::sleep(PATIENCE);
            fail("timeout: no click");
        });
    }

    let connection = Connection::connect_to_env().unwrap_or_else(|e| fail(&format!("connect: {e}")));
    let (globals, mut queue) =
        registry_queue_init::<Probe>(&connection).unwrap_or_else(|e| fail(&format!("registry: {e}")));
    let qh = queue.handle();

    let compositor: wl_compositor::WlCompositor =
        globals.bind(&qh, 4..=6, ()).unwrap_or_else(|_| fail("no wl_compositor"));
    let shm: wl_shm::WlShm = globals.bind(&qh, 1..=1, ()).unwrap_or_else(|_| fail("no wl_shm"));
    let wm_base: xdg_wm_base::XdgWmBase = globals.bind(&qh, 1..=6, ()).unwrap_or_else(|_| fail("no xdg_wm_base"));
    let seat: wl_seat::WlSeat = globals.bind(&qh, 1..=7, ()).unwrap_or_else(|_| fail("no wl_seat"));
    let decorations: zxdg_decoration_manager_v1::ZxdgDecorationManagerV1 =
        globals.bind(&qh, 1..=1, ()).unwrap_or_else(|_| fail("no zxdg_decoration_manager_v1"));
    let _pointer = seat.get_pointer(&qh, ());

    let surface = compositor.create_surface(&qh, ());
    let xdg = wm_base.get_xdg_surface(&surface, &qh, ());
    let toplevel = xdg.get_toplevel(&qh, ());
    toplevel.set_title("eQuanticOS probe".into());
    toplevel.set_app_id("eqos-probe-client".into());
    // The compositor draws the frame: the window is the content only.
    let decoration = decorations.get_toplevel_decoration(&toplevel, &qh, ());
    decoration.set_mode(zxdg_toplevel_decoration_v1::Mode::ServerSide);
    surface.commit();

    let mut probe = Probe {
        configured: false,
        asked: (0, 0),
        shown: None,
        pointer: (0.0, 0.0),
        clicked: None,
        closed: false,
    };

    loop {
        queue.blocking_dispatch(&mut probe).unwrap_or_else(|e| fail(&format!("dispatch: {e}")));
        if probe.closed {
            println!("EQUANTICOS_CLIENT_CLOSED");
            return;
        }
        if probe.configured {
            probe.configured = false;
            let size = match probe.asked {
                (w, h) if w > 0 && h > 0 => (w, h),
                _ => (WIDTH, HEIGHT),
            };
            if probe.shown != Some(size) {
                let buffer = make_buffer(&shm, &qh, size);
                surface.attach(Some(&buffer), 0, 0);
                surface.damage_buffer(0, 0, size.0, size.1);
                let what = if probe.shown.is_none() { "SHOWN" } else { "RESIZED" };
                println!("EQUANTICOS_CLIENT_{what} size={}x{}", size.0, size.1);
                probe.shown = Some(size);
            }
            // The acked state (a size, maximised, activated) takes effect with this commit.
            surface.commit();
        }
        if let Some(button) = probe.clicked.take().filter(|_| !stay) {
            let (x, y) = probe.pointer;
            println!("EQUANTICOS_CLIENT_CLICK button={button} x={} y={}", x.round(), y.round());
            return;
        }
    }
}

/// One shm buffer of `width` x `height` filled with COLOUR, in a file that is
/// unlinked at once.
fn make_buffer(shm: &wl_shm::WlShm, qh: &QueueHandle<Probe>, (width, height): (i32, i32)) -> wl_buffer::WlBuffer {
    let dir = std::env::var_os("XDG_RUNTIME_DIR").unwrap_or_else(|| fail("XDG_RUNTIME_DIR is not set"));
    let path = std::path::Path::new(&dir).join(format!("eqos-probe-{}", std::process::id()));
    let mut file = File::options()
        .read(true)
        .write(true)
        .create_new(true)
        .open(&path)
        .unwrap_or_else(|e| fail(&format!("shm file: {e}")));
    let _ = std::fs::remove_file(&path);
    let pixels: Vec<u8> = std::iter::repeat_n(COLOUR.to_le_bytes(), (width * height) as usize)
        .flatten()
        .collect();
    file.write_all(&pixels).unwrap_or_else(|e| fail(&format!("shm write: {e}")));
    let pool = shm.create_pool(file.as_fd(), pixels.len() as i32, qh, ());
    let buffer = pool.create_buffer(0, width, height, width * 4, wl_shm::Format::Argb8888, qh, ());
    pool.destroy();
    buffer
}

impl Dispatch<wl_registry::WlRegistry, GlobalListContents> for Probe {
    fn event(_: &mut Self, _: &wl_registry::WlRegistry, _: wl_registry::Event, _: &GlobalListContents, _: &Connection, _: &QueueHandle<Self>) {}
}

impl Dispatch<xdg_wm_base::XdgWmBase, ()> for Probe {
    fn event(_: &mut Self, base: &xdg_wm_base::XdgWmBase, event: xdg_wm_base::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        if let xdg_wm_base::Event::Ping { serial } = event {
            base.pong(serial);
        }
    }
}

impl Dispatch<xdg_surface::XdgSurface, ()> for Probe {
    fn event(probe: &mut Self, xdg: &xdg_surface::XdgSurface, event: xdg_surface::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        if let xdg_surface::Event::Configure { serial } = event {
            xdg.ack_configure(serial);
            probe.configured = true;
        }
    }
}

impl Dispatch<xdg_toplevel::XdgToplevel, ()> for Probe {
    fn event(probe: &mut Self, _: &xdg_toplevel::XdgToplevel, event: xdg_toplevel::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        match event {
            xdg_toplevel::Event::Configure { width, height, .. } => probe.asked = (width, height),
            xdg_toplevel::Event::Close => probe.closed = true,
            _ => {}
        }
    }
}

impl Dispatch<wl_pointer::WlPointer, ()> for Probe {
    fn event(probe: &mut Self, _: &wl_pointer::WlPointer, event: wl_pointer::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        match event {
            wl_pointer::Event::Enter { surface_x, surface_y, .. } | wl_pointer::Event::Motion { surface_x, surface_y, .. } => {
                probe.pointer = (surface_x, surface_y);
            }
            wl_pointer::Event::Button { button, state: WEnum::Value(wl_pointer::ButtonState::Pressed), .. } => {
                probe.clicked = Some(button);
            }
            _ => {}
        }
    }
}

macro_rules! ignore_events {
    ($($t:ty),*) => {$(
        impl Dispatch<$t, ()> for Probe {
            fn event(_: &mut Self, _: &$t, _: <$t as wayland_client::Proxy>::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {}
        }
    )*};
}
ignore_events!(
    wl_compositor::WlCompositor,
    wl_surface::WlSurface,
    wl_shm::WlShm,
    wl_shm_pool::WlShmPool,
    wl_buffer::WlBuffer,
    wl_seat::WlSeat,
    zxdg_decoration_manager_v1::ZxdgDecorationManagerV1,
    zxdg_toplevel_decoration_v1::ZxdgToplevelDecorationV1
);
