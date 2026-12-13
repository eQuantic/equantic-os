//! The compositor's state: Wayland globals, windows, the seat and the screen,
//! and the frame loop that ties them together.

use crate::{cursor, marks, screen::Screen, text};
use smithay::{
    backend::renderer::{
        element::{
            Kind,
            memory::{MemoryRenderBuffer, MemoryRenderBufferRenderElement},
            render_elements,
            surface::WaylandSurfaceRenderElement,
        },
        ImportDma,
        gles::GlesRenderer,
    },
    desktop::{
        PopupManager, Space, Window, WindowSurfaceType,
        space::{SpaceRenderElements, space_render_elements},
    },
    input::{Seat, SeatState, keyboard::XkbConfig},
    reexports::{
        calloop::{EventLoop, Interest, Mode as CalloopMode, PostAction, generic::Generic},
        wayland_server::{
            Display, DisplayHandle,
            backend::{ClientData, ClientId, DisconnectReason},
            protocol::wl_surface::WlSurface,
        },
    },
    utils::{Logical, Point},
    wayland::{
        compositor::{CompositorClientState, CompositorState},
        dmabuf::{DmabufFeedbackBuilder, DmabufGlobal, DmabufState},
        output::OutputManagerState,
        selection::data_device::DataDeviceState,
        shell::xdg::XdgShellState,
        shm::ShmState,
        socket::ListeningSocketSource,
    },
};
use std::{
    collections::{HashMap, HashSet},
    error::Error,
    sync::Arc,
    time::{Duration, Instant},
};

render_elements! {
    /// What a frame is made of, front to back: the pointer, the windows, then what is drawn on the
    /// desktop itself (the label). Pictures the compositor draws (the pointer, text) are Memory.
    pub FrameElement<=GlesRenderer>;
    Memory=MemoryRenderBufferRenderElement<GlesRenderer>,
    Space=SpaceRenderElements<GlesRenderer, WaylandSurfaceRenderElement<GlesRenderer>>,
}

/// The label on the desktop: the system's name, in the interface's typeface.
const LABEL: &str = "eQuanticOS";
/// Its distance from the left and bottom edges.
const LABEL_MARGIN: i32 = 24;

/// The desktop behind every window: brand blue, deepened.
pub const DESKTOP: [f32; 4] = [15.0 / 255.0, 37.0 / 255.0, 64.0 / 255.0, 1.0];

pub struct State {
    pub start: Instant,
    pub display: DisplayHandle,
    pub space: Space<Window>,
    pub popups: PopupManager,
    pub screen: Screen,
    pointer_image: MemoryRenderBuffer,
    /// The label on the desktop, and where it is.
    label: text::Label,
    label_at: Point<i32, Logical>,

    pub compositor_state: CompositorState,
    pub xdg_shell_state: XdgShellState,
    pub shm_state: ShmState,
    /// Keeps the wl_output and xdg-output globals alive.
    _output_manager_state: OutputManagerState,
    pub data_device_state: DataDeviceState,
    pub dmabuf_state: DmabufState,
    _dmabuf_global: DmabufGlobal,
    /// What each window's last buffer was: "shm" or "dmabuf".
    pub buffer_kinds: HashMap<WlSurface, &'static str>,
    pub seat_state: SeatState<State>,
    pub seat: Seat<State>,

    /// Something changed since the last frame.
    redraw: bool,
    /// Windows already placed on the desktop.
    placed: HashSet<WlSurface>,
    /// What the frame in flight shows, announced once it is on the screen.
    in_flight: Option<Shown>,
    announced_windows: HashSet<WlSurface>,
    /// Pointer motion from input since the last announced position.
    pub pointer_moved: bool,
    ready: bool,
}

struct Shown {
    windows: Vec<(WlSurface, String, String)>,
    pointer: Option<Point<i32, Logical>>,
}

impl State {
    pub fn new(
        event_loop: &mut EventLoop<'static, State>,
        display: Display<State>,
        screen: Screen,
        socket_name: &str,
    ) -> Result<Self, Box<dyn Error>> {
        let dh = display.handle();
        let compositor_state = CompositorState::new::<Self>(&dh);
        let xdg_shell_state = XdgShellState::new::<Self>(&dh);
        let shm_state = ShmState::new::<Self>(&dh, vec![]);
        let output_manager_state = OutputManagerState::new_with_xdg_output::<Self>(&dh);
        let data_device_state = DataDeviceState::new::<Self>(&dh);
        // linux-dmabuf: clients draw on the GPU and hand over the buffer, in
        // the formats the renderer can read, allocated on the screen's device.
        let mut dmabuf_state = DmabufState::new();
        let feedback = DmabufFeedbackBuilder::new(screen.node.dev_id(), screen.renderer.dmabuf_formats()).build()?;
        let dmabuf_global = dmabuf_state.create_global_with_default_feedback::<Self>(&dh, &feedback);
        let mut seat_state = SeatState::new();
        let mut seat: Seat<Self> = seat_state.new_wl_seat(&dh, "seat0");
        // The keymap comes from xkeyboard-config's data; without it there is
        // no keyboard, and that is a defect to see at once.
        seat.add_keyboard(XkbConfig::default(), 400, 30)
            .map_err(|e| format!("keyboard: no keymap ({e:?}); is xkeyboard-config installed?"))?;
        seat.add_pointer();

        let mut fonts = text::Text::new();
        let label = fonts.label(LABEL, "Inter", cosmic_text::Weight::SEMIBOLD, 20.0, [0xff, 0xff, 0xff]);
        // The label's picture has a margin of its own (text::PAD): the text, not the picture, sits
        // LABEL_MARGIN from the edges.
        let label_at: Point<i32, Logical> = (
            LABEL_MARGIN - text::PAD,
            screen.mode.size.h - LABEL_MARGIN - label.height + text::PAD,
        )
            .into();

        let mut space = Space::default();
        space.map_output(&screen.output, (0, 0));

        let handle = event_loop.handle();
        let listener = ListeningSocketSource::with_name(socket_name)?;
        handle.insert_source(listener, |stream, _, state| {
            if let Err(e) = state.display.insert_client(stream, Arc::new(ClientState::default())) {
                tracing::warn!("client refused: {e}");
            }
        })?;
        handle.insert_source(
            Generic::new(display, Interest::READ, CalloopMode::Level),
            |_, display, state| {
                // Safety: the display is never dropped while the loop runs.
                unsafe { display.get_mut().dispatch_clients(state).map_err(std::io::Error::other)? };
                Ok(PostAction::Continue)
            },
        )?;

        Ok(State {
            start: Instant::now(),
            display: dh,
            space,
            popups: PopupManager::default(),
            screen,
            pointer_image: cursor::arrow(),
            label_at,
            label,
            compositor_state,
            xdg_shell_state,
            shm_state,
            _output_manager_state: output_manager_state,
            data_device_state,
            dmabuf_state,
            _dmabuf_global: dmabuf_global,
            buffer_kinds: HashMap::new(),
            seat_state,
            seat,
            redraw: true,
            placed: HashSet::new(),
            in_flight: None,
            announced_windows: HashSet::new(),
            pointer_moved: false,
            ready: false,
        })
    }

    pub fn request_redraw(&mut self) {
        self.redraw = true;
    }

    /// Runs after every batch of events: draws a frame if one is due, and
    /// sends clients what they were told.
    pub fn after_dispatch(&mut self) {
        if self.redraw && self.screen.can_draw() {
            if let Err(e) = self.draw() {
                tracing::error!("frame not drawn: {e}");
            }
        }
        self.space.refresh();
        self.popups.cleanup();
        let _ = self.display.flush_clients();
    }

    fn draw(&mut self) -> Result<(), Box<dyn Error>> {
        self.redraw = false;
        let pointer = self.seat.get_pointer().expect("added in new");
        let location = pointer.current_location();
        let cursor = MemoryRenderBufferRenderElement::from_buffer(
            &mut self.screen.renderer,
            location.to_physical(1.0),
            &self.pointer_image,
            None,
            None,
            None,
            Kind::Cursor,
        )?;

        let label = MemoryRenderBufferRenderElement::from_buffer(
            &mut self.screen.renderer,
            self.label_at.to_f64().to_physical(1.0),
            &self.label.buffer,
            None,
            None,
            None,
            Kind::Unspecified,
        )?;

        let mut elements = vec![FrameElement::Memory(cursor)];
        elements.extend(
            space_render_elements(&mut self.screen.renderer, [&self.space], &self.screen.output, 1.0)?
                .into_iter()
                .map(FrameElement::Space),
        );
        elements.push(FrameElement::Memory(label));
        if !self.screen.draw(&elements, DESKTOP)? {
            // Nothing changed on the screen, so no vblank will come: clients
            // waiting for a frame callback get it now.
            self.send_frames();
            return Ok(());
        }

        let windows = self
            .space
            .elements()
            .filter_map(|w| {
                let surface = w.toplevel()?.wl_surface().clone();
                if !self.placed.contains(&surface) {
                    return None;
                }
                let geometry = self.space.element_geometry(w)?;
                let app_id = smithay::wayland::compositor::with_states(&surface, |states| {
                    states
                        .data_map
                        .get::<smithay::wayland::shell::xdg::XdgToplevelSurfaceData>()
                        .and_then(|d| d.lock().ok()?.app_id.clone())
                })
                .unwrap_or_default();
                let place = format!(
                    "{},{},{}x{} buffer={}",
                    geometry.loc.x,
                    geometry.loc.y,
                    geometry.size.w,
                    geometry.size.h,
                    self.buffer_kinds.get(&surface).copied().unwrap_or("none")
                );
                Some((surface, app_id, place))
            })
            .collect();
        let pointer = self.pointer_moved.then(|| location.to_i32_round());
        self.pointer_moved = false;
        self.in_flight = Some(Shown { windows, pointer });
        Ok(())
    }

    /// The frame in flight is on the screen: say what it shows, and let
    /// clients draw their next one.
    pub fn frame_shown(&mut self) {
        self.screen.shown();
        if !self.ready {
            self.ready = true;
            let mode = self.screen.mode;
            marks::mark(&format!(
                "EQUANTICOS_COMPOSITOR_READY output={} mode={}x{}@{} socket={} renderer={}",
                self.screen.connector_name,
                mode.size.w,
                mode.size.h,
                (mode.refresh + 500) / 1000,
                crate::SOCKET_NAME,
                self.screen.renderer_name
            ));
            marks::mark(&format!(
                // The box is the text's, inside the picture's own margin.
                "EQUANTICOS_TEXT label=\"{}\" font={} box={},{},{}x{}",
                LABEL,
                self.label.family,
                self.label_at.x + text::PAD,
                self.label_at.y + text::PAD,
                self.label.width - 2 * text::PAD,
                self.label.height - 2 * text::PAD
            ));
            marks::notify_ready();
        }
        if let Some(shown) = self.in_flight.take() {
            for (surface, app_id, place) in shown.windows {
                if self.announced_windows.insert(surface) {
                    marks::mark(&format!("EQUANTICOS_WINDOW_MAPPED app_id={app_id} geometry={place}"));
                }
            }
            if let Some(p) = shown.pointer {
                marks::mark(&format!("EQUANTICOS_POINTER x={} y={}", p.x, p.y));
            }
        }
        self.send_frames();
    }

    fn send_frames(&mut self) {
        let output = self.screen.output.clone();
        let now = self.start.elapsed();
        for window in self.space.elements() {
            window.send_frame(&output, now, Some(Duration::ZERO), |_, _| Some(output.clone()));
        }
        let _ = self.display.flush_clients();
    }

    /// Places a window the first time it has a size: centred on the screen,
    /// raised, and given the keyboard.
    pub fn place_if_new(&mut self, window: &Window) {
        let Some(toplevel) = window.toplevel() else { return };
        let surface = toplevel.wl_surface().clone();
        let size = window.geometry().size;
        if self.placed.contains(&surface) || size.w <= 0 || size.h <= 0 {
            return;
        }
        let screen = self.screen.mode.size;
        let loc = ((screen.w - size.w) / 2, (screen.h - size.h) / 2);
        self.space.map_element(window.clone(), loc, true);
        self.placed.insert(surface.clone());
        let serial = smithay::utils::SERIAL_COUNTER.next_serial();
        if let Some(keyboard) = self.seat.get_keyboard() {
            keyboard.set_focus(self, Some(surface), serial);
        }
    }

    pub fn surface_under(&self, pos: Point<f64, Logical>) -> Option<(WlSurface, Point<f64, Logical>)> {
        self.space.element_under(pos).and_then(|(window, location)| {
            window
                .surface_under(pos - location.to_f64(), WindowSurfaceType::ALL)
                .map(|(s, p)| (s, (p + location).to_f64()))
        })
    }
}

#[derive(Default)]
pub struct ClientState {
    pub compositor_state: CompositorClientState,
}

impl ClientData for ClientState {
    fn initialized(&self, _client_id: ClientId) {}
    fn disconnected(&self, _client_id: ClientId, _reason: DisconnectReason) {}
}
