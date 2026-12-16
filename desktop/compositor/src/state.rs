//! The compositor's state: Wayland globals, windows and their frames, the seat and the screen, and
//! the frame loop that ties them together.

use crate::{
    cursor,
    frame::{self, BAR, Control, Frame},
    marks,
    screen::Screen,
    shape::{self, Clipped, Painted, Shaders},
    text,
    topbar::{self, TopBar},
};
use eqos_chrome::{
    Colour, Text, bar,
    grip::{self, Direction, Edges},
    text::Style,
};
use smithay::{
    backend::renderer::{
        ImportDma,
        element::{
            Kind,
            memory::{MemoryRenderBuffer, MemoryRenderBufferRenderElement},
            render_elements,
            surface::{WaylandSurfaceRenderElement, render_elements_from_surface_tree},
        },
        gles::{GlesRenderer, element::PixelShaderElement},
    },
    desktop::{PopupManager, Space, Window, WindowSurfaceType},
    input::{Seat, SeatState, keyboard::XkbConfig},
    reexports::{
        calloop::{EventLoop, Interest, Mode as CalloopMode, PostAction, generic::Generic},
        wayland_protocols::xdg::shell::server::xdg_toplevel,
        wayland_server::{
            Display, DisplayHandle, Resource,
            backend::{ClientData, ClientId, DisconnectReason},
            protocol::wl_surface::WlSurface,
        },
    },
    utils::{Logical, Point, Rectangle, SERIAL_COUNTER, Serial},
    wayland::{
        compositor::{CompositorClientState, CompositorState, with_states},
        shell::xdg::SurfaceCachedState,
        dmabuf::{DmabufFeedbackBuilder, DmabufGlobal, DmabufState},
        output::OutputManagerState,
        selection::data_device::DataDeviceState,
        shell::xdg::{XdgShellState, XdgToplevelSurfaceData, decoration::XdgDecorationState},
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
    /// What a frame is made of, front to back: the pointer and the top bar, then each window from
    /// the top down (its popups, its surfaces, its bar, its edge, its shadow), then what is drawn on
    /// the desktop itself (the label). Pictures the compositor draws (the pointer, text, bars) are
    /// Memory; a framed window's surfaces are Clipped to its corners; its edge and shadow are
    /// Shaders.
    pub FrameElement<=GlesRenderer>;
    Memory=MemoryRenderBufferRenderElement<GlesRenderer>,
    Surface=WaylandSurfaceRenderElement<GlesRenderer>,
    Clipped=Clipped,
    Shader=PixelShaderElement,
}

/// The label on the desktop: the system's name, in the interface's typeface.
const LABEL: &str = "eQuanticOS";
/// Its distance from the left and bottom edges.
const LABEL_MARGIN: i32 = 24;

/// The desktop behind every window: brand blue, deepened.
pub const DESKTOP: [f32; 4] = [15.0 / 255.0, 37.0 / 255.0, 64.0 / 255.0, 1.0];

/// Two presses on a bar closer than this, in time and in distance, are a double-click.
const DOUBLE_CLICK_MS: u32 = 400;
const DOUBLE_CLICK_PX: f64 = 4.0;

/// What is under a point on the screen.
pub enum Hit {
    /// A window's bar, and the control whose target is there.
    Bar(Window, Option<Control>),
    /// The top bar.
    TopBar,
    /// A client's surface, and where the surface's origin is.
    Client(Window, WlSurface, Point<f64, Logical>),
    /// A framed window's grip: the band of a side, or a corner's L, and the sides it moves.
    Grip(Window, Edges),
}

/// A window being resized: the sides moved, and its content where the drag began.
pub struct Resizing {
    pub edges: Edges,
    pub initial: Rectangle<i32, Logical>,
    /// The button is down. After it comes up, the window is kept here until its client lets the
    /// resizing state go, so that its last sizes are laid out like the others.
    pub held: bool,
}

/// The smallest a framed window's content is made: room for its bar's three controls and a title,
/// and a strip of content below.
const MIN_SIZE: (i32, i32) = (160, 80);

/// The line that lights a grip up: 2 px of accent-300 (Foundations), over the frame's edge and the
/// pixel outside it.
const GRIP_LINE: i32 = 2;
const GRIP_COLOUR: Colour = Colour::rgb(0x66, 0xa9, 0xea);

/// The first press of a possible double-click on a bar.
struct BarPress {
    surface: WlSurface,
    time: u32,
    at: Point<f64, Logical>,
}

pub struct State {
    pub start: Instant,
    pub display: DisplayHandle,
    pub space: Space<Window>,
    pub popups: PopupManager,
    pub screen: Screen,
    pointer_image: MemoryRenderBuffer,
    /// The pointers over a window's grips, by the way they resize, with their hotspots.
    resize_pointers: HashMap<Direction, (MemoryRenderBuffer, Point<i32, Logical>)>,
    /// The grip the pointer is over, and its window's surface; and the line lighting it up.
    grip_hover: Option<(WlSurface, Edges)>,
    grip_light: Option<(Painted, WlSurface)>,
    /// The windows being resized.
    pub resizing: HashMap<WlSurface, Resizing>,
    /// What is under the pointer must be found again: windows changed under it.
    hover_stale: bool,
    fonts: Text,
    /// What draws a framed window's shape: its corners, its edge and its shadow.
    shaders: Shaders,
    /// The label on the desktop, and where it is.
    label: text::Label,
    label_at: Point<i32, Logical>,

    pub compositor_state: CompositorState,
    pub xdg_shell_state: XdgShellState,
    /// Keeps the xdg-decoration global alive.
    _xdg_decoration_state: XdgDecorationState,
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
    /// The frames of the windows that have one.
    frames: HashMap<WlSurface, Frame>,
    /// The window whose controls the pointer is over.
    hover: Option<WlSurface>,
    /// The control held down, and its window.
    pub pressed: Option<(WlSurface, Control)>,
    /// The window being dragged.
    pub moving: Option<WlSurface>,
    last_bar_press: Option<BarPress>,
    /// Where a maximised window was, to go back to.
    restore_to: HashMap<WlSurface, Rectangle<i32, Logical>>,
    /// Windows laid out maximised, after their client took the state on.
    laid_out_maximised: HashSet<WlSurface>,
    /// What the frame in flight shows, reported once it is on the screen.
    in_flight: Option<Shown>,
    /// What was last reported of each window.
    reported: HashMap<WlSurface, Report>,
    /// The top bar, and what was last reported of it: the app's name and the clock.
    top_bar: TopBar,
    reported_top: Option<(String, String)>,
    /// Pointer motion from input since the last reported position.
    pub pointer_moved: bool,
    ready: bool,
}

/// A window as a frame shows it, as the boot test reads it.
#[derive(Clone, PartialEq)]
struct Report {
    app_id: String,
    geometry: Rectangle<i32, Logical>,
    buffer: &'static str,
    decoration: &'static str,
    maximised: bool,
}

impl Report {
    fn geometry(&self) -> String {
        let Rectangle { loc, size } = self.geometry;
        format!("{},{},{}x{}", loc.x, loc.y, size.w, size.h)
    }
}

struct Shown {
    windows: Vec<(WlSurface, Report)>,
    /// The windows being dragged or resized then: their geometry is reported when the drag ends.
    held: HashSet<WlSurface>,
    pointer: Option<Point<i32, Logical>>,
    /// The top bar's app name and clock.
    top: Option<(String, String)>,
}

impl State {
    pub fn new(
        event_loop: &mut EventLoop<'static, State>,
        display: Display<State>,
        mut screen: Screen,
        socket_name: &str,
    ) -> Result<Self, Box<dyn Error>> {
        let dh = display.handle();
        let compositor_state = CompositorState::new::<Self>(&dh);
        let xdg_shell_state = XdgShellState::new::<Self>(&dh);
        // xdg-decoration: a client can ask the compositor to draw its frame.
        let xdg_decoration_state = XdgDecorationState::new::<Self>(&dh);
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

        let shaders = Shaders::compile(&mut screen.renderer).map_err(|e| format!("shaders: {e}"))?;
        let mut fonts = Text::new(text::FONTS);
        let style = Style { family: "Inter", weight: eqos_chrome::text::Weight::SEMIBOLD, size: 20.0, rgb: [0xff; 3], tabular: false };
        let label = text::label(&mut fonts, LABEL, style);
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
        topbar::watch_clock(&handle)?;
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
            resize_pointers: cursor::resize_pointers(),
            grip_hover: None,
            grip_light: None,
            resizing: HashMap::new(),
            hover_stale: false,
            fonts,
            shaders,
            label_at,
            label,
            compositor_state,
            xdg_shell_state,
            _xdg_decoration_state: xdg_decoration_state,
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
            frames: HashMap::new(),
            hover: None,
            pressed: None,
            moving: None,
            last_bar_press: None,
            restore_to: HashMap::new(),
            laid_out_maximised: HashSet::new(),
            in_flight: None,
            reported: HashMap::new(),
            top_bar: TopBar::new(),
            reported_top: None,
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
        if std::mem::take(&mut self.hover_stale) {
            self.refresh_hover();
        }
        // A drag's sizes go to the client once a batch of input, not once a motion event: a mouse
        // reporting at 1000 Hz would otherwise ask for sizes faster than any client draws them.
        let resized: Vec<WlSurface> = self.resizing.iter().filter(|(_, r)| r.held).map(|(s, _)| s.clone()).collect();
        for surface in resized {
            if let Some(toplevel) = self.window_for(&surface).and_then(|w| w.toplevel().cloned()) {
                toplevel.send_pending_configure();
            }
        }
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
        self.update_frames();
        self.update_top_bar();
        // The grip being dragged, or else the one the pointer is over.
        let grip = self
            .resizing
            .iter()
            .find(|(_, r)| r.held)
            .map(|(surface, r)| (surface.clone(), r.edges))
            .or_else(|| self.grip_hover.clone());
        self.update_grip_light(grip.clone());
        let pointer = self.seat.get_pointer().expect("added in new");
        let location = pointer.current_location();
        let renderer = &mut self.screen.renderer;
        let (image, hotspot) = match grip.and_then(|(_, edges)| self.resize_pointers.get(&edges.direction())) {
            Some((buffer, hotspot)) => (buffer, *hotspot),
            None => (&self.pointer_image, Point::from((0, 0))),
        };
        let cursor = MemoryRenderBufferRenderElement::from_buffer(
            renderer,
            (location - hotspot.to_f64()).to_physical(1.0),
            image,
            None,
            None,
            None,
            Kind::Cursor,
        )?;
        let label = MemoryRenderBufferRenderElement::from_buffer(
            renderer,
            self.label_at.to_f64().to_physical(1.0),
            &self.label.buffer,
            None,
            None,
            None,
            Kind::Unspecified,
        )?;

        // Above every window, below the pointer.
        let top_bar = MemoryRenderBufferRenderElement::from_buffer(
            renderer,
            (0.0, 0.0),
            &self.top_bar.buffer,
            None,
            None,
            None,
            Kind::Unspecified,
        )?;
        let mut elements = vec![FrameElement::Memory(cursor), FrameElement::Memory(top_bar)];
        for window in self.space.elements().rev() {
            let Some(loc) = self.space.element_location(window) else { continue };
            let Some(toplevel) = window.toplevel() else { continue };
            let surface = toplevel.wl_surface();
            let geometry = window.geometry();
            let origin = (loc - geometry.loc).to_physical(1);
            // Its popups, above all of it, and never cut: a menu may reach past the window.
            for (popup, offset) in PopupManager::popups_for_surface(surface) {
                let at = origin + (geometry.loc + offset - popup.geometry().loc).to_physical(1);
                let popups = render_elements_from_surface_tree(renderer, popup.wl_surface(), at, 1.0, 1.0, Kind::Unspecified);
                elements.extend(popups.into_iter().map(FrameElement::Surface));
            }
            // Its lit grip, over its content and bar, and under any window above it.
            if let Some((light, _)) = self.grip_light.as_ref().filter(|(_, lit)| lit == surface) {
                elements.push(FrameElement::Shader(light.element().clone()));
            }
            let surfaces: Vec<WaylandSurfaceRenderElement<GlesRenderer>> =
                render_elements_from_surface_tree(renderer, surface, origin, 1.0, 1.0, Kind::Unspecified);
            let content = Rectangle::new(loc, geometry.size);
            let frame = self.frames.get(surface);
            if frame.is_some() && !frame::maximised(toplevel) {
                let (clip, radius) = frame::clip(content);
                let clip = clip.to_physical(1);
                elements.extend(surfaces.into_iter().map(|s| FrameElement::Clipped(Clipped::new(s, &self.shaders, clip, radius))));
            } else {
                elements.extend(surfaces.into_iter().map(FrameElement::Surface));
            }
            let Some(frame) = frame else { continue };
            elements.push(FrameElement::Memory(MemoryRenderBufferRenderElement::from_buffer(
                renderer,
                frame::bar_rect(content).loc.to_f64().to_physical(1.0),
                &frame.bar,
                None,
                None,
                None,
                Kind::Unspecified,
            )?));
            for painted in [&frame.edge, &frame.shadow].into_iter().flatten() {
                elements.push(FrameElement::Shader(painted.element().clone()));
            }
        }
        elements.push(FrameElement::Memory(label));

        let pointer = self.pointer_moved.then(|| location.to_i32_round());
        self.pointer_moved = false;
        let top = self.top_bar.look().map(|l| (l.app.clone(), l.clock.clone()));
        let held = self.moving.iter().cloned().chain(self.resizing.iter().filter(|(_, r)| r.held).map(|(s, _)| s.clone()));
        let shown = Shown { windows: self.snapshot(), held: held.collect(), pointer, top };
        if self.screen.draw(&elements, DESKTOP)? {
            self.in_flight = Some(shown);
        } else {
            // Nothing changed on the screen: it already shows this, and no vblank will come.
            // Report it now, and let clients waiting for a frame callback have it.
            self.report(shown);
            self.send_frames();
        }
        Ok(())
    }

    /// Formats the clock again: the minute turned, or the wall clock was set.
    pub fn refresh_clock(&mut self) {
        self.top_bar.clock = topbar::clock_now();
        self.request_redraw();
    }

    /// Brings the top bar up to the active window and the clock.
    fn update_top_bar(&mut self) {
        let focus = self.seat.get_keyboard().and_then(|k| k.current_focus());
        let app = match focus.filter(|s| self.placed.contains(s)) {
            Some(surface) => self.top_bar.app_name(&app_id(&surface), &title(&surface)),
            None => String::new(),
        };
        let look = topbar::Look { width: self.screen.mode.size.w, app, clock: self.top_bar.clock.clone() };
        self.top_bar.update(look, &mut self.fonts);
    }

    /// Brings every frame up to its window: a frame for each placed window that wants one.
    fn update_frames(&mut self) {
        let focus = self.seat.get_keyboard().and_then(|k| k.current_focus());
        let mut framed = HashSet::new();
        let windows: Vec<Window> = self.space.elements().cloned().collect();
        for window in windows {
            let Some(toplevel) = window.toplevel() else { continue };
            let surface = toplevel.wl_surface();
            if !self.placed.contains(surface) || !frame::wanted(toplevel) {
                continue;
            }
            let Some(loc) = self.space.element_location(&window) else { continue };
            let size = window.geometry().size;
            let look = bar::Look {
                width: size.w + 2 * frame::EDGE,
                title: title(surface),
                active: focus.as_ref() == Some(surface),
                hover: self.hover.as_ref() == Some(surface),
                pressed: self.pressed.as_ref().filter(|(s, _)| s == surface).map(|(_, c)| *c),
                maximised: frame::maximised(toplevel),
            };
            let content = Rectangle::new(loc, size);
            self.frames.entry(surface.clone()).or_insert_with(Frame::new).update(look, content, &mut self.fonts, &self.shaders);
            framed.insert(surface.clone());
        }
        self.frames.retain(|surface, _| framed.contains(surface));
    }

    /// Every placed window, as the screen will show it.
    fn snapshot(&self) -> Vec<(WlSurface, Report)> {
        self.space
            .elements()
            .filter_map(|w| {
                let toplevel = w.toplevel()?;
                let surface = toplevel.wl_surface().clone();
                if !self.placed.contains(&surface) {
                    return None;
                }
                let geometry = Rectangle::new(self.space.element_location(w)?, w.geometry().size);
                let report = Report {
                    app_id: marks::clean(&app_id(&surface)),
                    geometry,
                    buffer: self.buffer_kinds.get(&surface).copied().unwrap_or("none"),
                    decoration: if frame::wanted(toplevel) { "server" } else { "client" },
                    maximised: frame::maximised(toplevel),
                };
                Some((surface, report))
            })
            .collect()
    }

    /// Says what the screen now shows that it did not before: one line per window that appeared,
    /// moved, changed state or went away.
    fn report(&mut self, shown: Shown) {
        let mut present = HashSet::new();
        for (surface, now) in shown.windows {
            present.insert(surface.clone());
            let what = match self.reported.get(&surface) {
                None => {
                    marks::mark(&format!(
                        "EQUANTICOS_WINDOW_MAPPED app_id={} geometry={} buffer={} decoration={}",
                        now.app_id,
                        now.geometry(),
                        now.buffer,
                        now.decoration
                    ));
                    self.reported.insert(surface, now);
                    continue;
                }
                // Its place or size is reported once, when the drag ends.
                Some(_) if shown.held.contains(&surface) => continue,
                Some(before) if before.maximised != now.maximised => {
                    if now.maximised { "MAXIMISED" } else { "RESTORED" }
                }
                Some(before) if before.geometry.size != now.geometry.size => "RESIZED",
                Some(before) if before.geometry.loc != now.geometry.loc => "MOVED",
                Some(_) => continue,
            };
            marks::mark(&format!("EQUANTICOS_WINDOW_{what} app_id={} geometry={}", now.app_id, now.geometry()));
            self.reported.insert(surface, now);
        }
        let gone: Vec<WlSurface> = self.reported.keys().filter(|s| !present.contains(*s)).cloned().collect();
        for surface in gone {
            if let Some(before) = self.reported.remove(&surface) {
                marks::mark(&format!("EQUANTICOS_WINDOW_UNMAPPED app_id={}", before.app_id));
            }
        }
        if shown.top.is_some() && shown.top != self.reported_top {
            if let Some((app, clock)) = &shown.top {
                marks::mark(&format!("EQUANTICOS_TOPBAR app=\"{}\" clock=\"{clock}\"", marks::clean(app)));
            }
            self.reported_top = shown.top;
        }
        if let Some(p) = shown.pointer {
            marks::mark(&format!("EQUANTICOS_POINTER x={} y={}", p.x, p.y));
        }
    }

    /// The frame in flight is on the screen: say what it shows, and let
    /// clients draw their next one.
    pub fn frame_shown(&mut self) {
        self.screen.shown();
        if !self.ready {
            self.ready = true;
            let mode = self.screen.mode;
            marks::mark(&format!(
                "EQUANTICOS_COMPOSITOR_READY output={} mode={}x{}@{} socket={} renderer={} session={}",
                self.screen.connector_name,
                mode.size.w,
                mode.size.h,
                (mode.refresh + 500) / 1000,
                crate::SOCKET_NAME,
                self.screen.renderer_name,
                // The logind session its unit opened, which libseat took the devices through.
                std::env::var("XDG_SESSION_ID").unwrap_or_else(|_| "none".into())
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
            self.report(shown);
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

    /// Places a window the first time it has a size: the framed window, bar included, centred on the
    /// screen, raised, and given the keyboard.
    pub fn place_if_new(&mut self, window: &Window) {
        let Some(toplevel) = window.toplevel() else { return };
        let surface = toplevel.wl_surface().clone();
        let size = window.geometry().size;
        if self.placed.contains(&surface) || size.w <= 0 || size.h <= 0 {
            return;
        }
        self.space.map_element(window.clone(), self.centred(window), true);
        self.placed.insert(surface);
        self.focus_window(Some(window), SERIAL_COUNTER.next_serial());
    }

    /// The screen less the top bar: where windows are placed, maximised and dragged.
    fn screen_area(&self) -> Rectangle<i32, Logical> {
        let screen = self.screen.mode.size;
        Rectangle::new((0, topbar::HEIGHT).into(), (screen.w, screen.h - topbar::HEIGHT).into())
    }

    /// Where `window`'s content goes for the framed window, bar included, to be centred in the
    /// screen's area below the top bar, with its own bar in that area.
    fn centred(&self, window: &Window) -> Point<i32, Logical> {
        let size = window.geometry().size;
        let top = if window.toplevel().is_some_and(frame::wanted) { BAR } else { 0 };
        let area = self.screen_area();
        let y = area.loc.y + ((area.size.h - size.h - top) / 2).max(0) + top;
        (area.loc.x + (area.size.w - size.w) / 2, y).into()
    }

    /// Raises `window` and gives it the keyboard, or takes the keyboard from every window. The active
    /// window is the one with the keyboard, and its client is told (xdg-shell's `activated`).
    pub fn focus_window(&mut self, window: Option<&Window>, serial: Serial) {
        let Some(keyboard) = self.seat.get_keyboard() else { return };
        match window {
            Some(window) => {
                self.space.raise_element(window, true);
                keyboard.set_focus(self, window.toplevel().map(|t| t.wl_surface().clone()), serial);
            }
            None => {
                for window in self.space.elements() {
                    window.set_activated(false);
                }
                keyboard.set_focus(self, Option::<WlSurface>::None, serial);
            }
        }
        for window in self.space.elements() {
            if let Some(toplevel) = window.toplevel().filter(|t| t.is_initial_configure_sent()) {
                toplevel.send_pending_configure();
            }
        }
        self.request_redraw();
    }

    /// What is under `pos`: windows from the top down, each window's popups first, then its bar,
    /// then its content, so a position on a bar is never a window's below it. A framed window is hit
    /// only on its shape: a corner cut away is the desktop's, or the window's below.
    pub fn hit(&self, pos: Point<f64, Logical>) -> Option<Hit> {
        if pos.y < f64::from(topbar::HEIGHT) {
            return Some(Hit::TopBar);
        }
        for window in self.space.elements().rev() {
            let Some(toplevel) = window.toplevel() else { continue };
            if !self.placed.contains(toplevel.wl_surface()) {
                continue;
            }
            let Some(loc) = self.space.element_location(window) else { continue };
            let geometry = window.geometry();
            let origin = (loc - geometry.loc).to_f64();
            let client = |kind| {
                window
                    .surface_under(pos - origin, kind | WindowSurfaceType::SUBSURFACE)
                    .map(|(surface, at)| Hit::Client(window.clone(), surface, at.to_f64() + origin))
            };
            if let Some(hit) = client(WindowSurfaceType::POPUP) {
                return Some(hit);
            }
            if self.frames.contains_key(toplevel.wl_surface()) {
                let content = Rectangle::new(loc, geometry.size);
                let maximised = frame::maximised(toplevel);
                // Its grips first: a side's band reaches outside the frame, over what is under it.
                if !maximised {
                    let outer = frame::outer_rect(content);
                    let rect = [outer.loc.x, outer.loc.y, outer.size.w, outer.size.h];
                    if let Some(edges) = grip::at(rect, pos.x, pos.y) {
                        return Some(Hit::Grip(window.clone(), edges));
                    }
                }
                // The shape is the target where it is drawn cut: a maximised window is not.
                if !maximised && !frame::on_shape(content, pos) {
                    continue;
                }
                let bar = frame::bar_rect(content);
                if bar.to_f64().contains(pos) {
                    let at = pos - bar.loc.to_f64();
                    let control = bar::control_at(at.x.floor() as i32, at.y.floor() as i32);
                    return Some(Hit::Bar(window.clone(), control));
                }
            }
            if let Some(hit) = client(WindowSurfaceType::TOPLEVEL) {
                return Some(hit);
            }
        }
        None
    }

    /// The client surface under `pos`, for the pointer's focus: none over a bar.
    pub fn surface_under(&self, pos: Point<f64, Logical>) -> Option<(WlSurface, Point<f64, Logical>)> {
        match self.hit(pos)? {
            Hit::Client(_, surface, origin) => Some((surface, origin)),
            Hit::Bar(..) | Hit::TopBar | Hit::Grip(..) => None,
        }
    }

    /// The control whose target is under `pos`, and its window.
    pub fn control_under(&self, pos: Point<f64, Logical>) -> Option<(Window, Control)> {
        match self.hit(pos)? {
            Hit::Bar(window, Some(control)) => Some((window, control)),
            _ => None,
        }
    }

    /// Notes which window's controls the pointer is over, whose glyphs then show.
    pub fn update_hover(&mut self, pos: Point<f64, Logical>) {
        let (hover, grip) = match self.hit(pos) {
            Some(Hit::Bar(window, Some(_))) => (window.toplevel().map(|t| t.wl_surface().clone()), None),
            // A grip shows only when the pointer is free: not while a window is dragged or a control held.
            Some(Hit::Grip(window, edges)) if self.moving.is_none() && self.pressed.is_none() => {
                (None, window.toplevel().map(|t| (t.wl_surface().clone(), edges)))
            }
            _ => (None, None),
        };
        if hover != self.hover || grip != self.grip_hover {
            self.hover = hover;
            self.grip_hover = grip;
            self.request_redraw();
        }
    }

    /// Lights up `grip`, the sides of a framed window: a ring over its frame's edge, drawn only within
    /// the grip's own band or L, so that it follows the rounded corners.
    fn update_grip_light(&mut self, grip: Option<(WlSurface, Edges)>) {
        let found = grip.and_then(|(surface, edges)| {
            let window = self.window_for(&surface)?;
            let loc = self.space.element_location(&window)?;
            let framed = self.frames.contains_key(&surface) && !window.toplevel().is_some_and(frame::maximised);
            framed.then(|| (frame::outer_rect(Rectangle::new(loc, window.geometry().size)), edges, surface))
        });
        let Some((outer, edges, surface)) = found else {
            self.grip_light = None;
            return;
        };
        let [x, y, w, h] = edges.area([outer.loc.x, outer.loc.y, outer.size.w, outer.size.h]);
        let area = Rectangle::new((x, y).into(), (w, h).into());
        let grown = Rectangle::new((outer.loc.x - 1, outer.loc.y - 1).into(), (outer.size.w + 2, outer.size.h + 2).into());
        let colour = GRIP_COLOUR.premultiplied();
        let mut slot = self.grip_light.take().filter(|(_, lit)| lit == &surface).map(|(painted, _)| painted);
        shape::ring(&mut slot, &self.shaders, area, grown, frame::radius(false) + 1, GRIP_LINE, colour);
        self.grip_light = slot.map(|painted| (painted, surface));
    }

    /// Starts resizing `window` by `edges`, unless it is maximised: answers whether it did.
    pub fn start_resize(&mut self, window: &Window, edges: Edges) -> bool {
        let Some(toplevel) = window.toplevel() else { return false };
        if frame::maximised(toplevel) {
            return false;
        }
        let Some(loc) = self.space.element_location(window) else { return false };
        let initial = Rectangle::new(loc, window.geometry().size);
        self.resizing.insert(toplevel.wl_surface().clone(), Resizing { edges, initial, held: true });
        self.request_redraw();
        true
    }

    /// Sets the size the pointer gives a window being resized, `delta` from the press: within the
    /// client's limits and the compositor's floor, and with its bar below the top bar. The size goes
    /// to the client after the batch of input (`after_dispatch`), and the window is laid out when the
    /// client commits it (`lay_out`).
    pub fn resize_to(&mut self, window: &Window, delta: Point<i32, Logical>) {
        let Some(toplevel) = window.toplevel() else { return };
        let Some(resizing) = self.resizing.get(toplevel.wl_surface()).filter(|r| r.held) else { return };
        let (edges, initial) = (resizing.edges, resizing.initial);
        let grow = |near: bool, far: bool, d: i32| if near { -d } else if far { d } else { 0 };
        let mut w = initial.size.w + grow(edges.left, edges.right, delta.x);
        let mut h = initial.size.h + grow(edges.top, edges.bottom, delta.y);
        let (min, max) = with_states(toplevel.wl_surface(), |states| {
            let mut cached = states.cached_state.get::<SurfaceCachedState>();
            let current = cached.current();
            (current.min_size, current.max_size)
        });
        let (min_w, min_h) = (min.w.max(MIN_SIZE.0), min.h.max(MIN_SIZE.1));
        // A maximum of 0 is none.
        if max.w > 0 {
            w = w.min(max.w);
        }
        if max.h > 0 {
            h = h.min(max.h);
        }
        if edges.top {
            let top = topbar::HEIGHT + if frame::wanted(toplevel) { BAR } else { 0 };
            h = h.min((initial.loc.y + initial.size.h - top).max(min_h));
        }
        let size = (w.max(min_w), h.max(min_h));
        toplevel.with_pending_state(|s| {
            s.states.set(xdg_toplevel::State::Resizing);
            s.size = Some(size.into());
        });
    }

    /// The button came up: the client is told the drag is over, and the window's geometry is
    /// reported once it shows.
    pub fn resize_released(&mut self, window: &Window) {
        let Some(toplevel) = window.toplevel() else { return };
        let surface = toplevel.wl_surface().clone();
        if let Some(resizing) = self.resizing.get_mut(&surface) {
            resizing.held = false;
        }
        toplevel.with_pending_state(|s| {
            s.states.unset(xdg_toplevel::State::Resizing);
        });
        let sent = toplevel.is_initial_configure_sent() && toplevel.send_pending_configure().is_some();
        // A press with no motion asked nothing: there is no commit to wait for.
        if !sent && !toplevel.current_state().states.contains(xdg_toplevel::State::Resizing) {
            self.resizing.remove(&surface);
        }
        // Called from the grab's end, with the pointer held: what is under it is found again after
        // the batch (`after_dispatch`), not here, where asking the pointer would wait on itself.
        self.hover_stale = true;
        self.request_redraw();
    }

    /// True when this press on `window`'s bar is the second of a double-click.
    pub fn double_click(&mut self, window: &Window, time: u32, at: Point<f64, Logical>) -> bool {
        let Some(surface) = window.toplevel().map(|t| t.wl_surface().clone()) else { return false };
        let double = self.last_bar_press.as_ref().is_some_and(|p| {
            p.surface == surface
                && time.wrapping_sub(p.time) <= DOUBLE_CLICK_MS
                && (p.at.x - at.x).abs() <= DOUBLE_CLICK_PX
                && (p.at.y - at.y).abs() <= DOUBLE_CLICK_PX
        });
        self.last_bar_press = if double { None } else { Some(BarPress { surface, time, at }) };
        double
    }

    /// Moves `window`'s content to `to`, keeping its bar reachable: its top stays on the screen,
    /// and some of the window stays in view across.
    pub fn move_window(&mut self, window: &Window, to: Point<i32, Logical>) {
        const KEEP: i32 = 64;
        // A window that closed while it was dragged stays closed: the grab outlives it until the
        // button is released.
        if !window.toplevel().is_some_and(|t| self.placed.contains(t.wl_surface())) {
            return;
        }
        let screen = self.screen.mode.size;
        let size = window.geometry().size;
        let top = topbar::HEIGHT + if window.toplevel().is_some_and(frame::wanted) { BAR } else { 0 };
        let (left, right) = (KEEP - size.w, screen.w - KEEP);
        let x = to.x.clamp(left.min(right), right);
        let y = to.y.clamp(top, (screen.h - KEEP).max(top));
        self.space.map_element(window.clone(), (x, y), false);
        self.request_redraw();
    }

    /// What a released control does.
    pub fn act(&mut self, window: &Window, control: Control) {
        let Some(toplevel) = window.toplevel() else { return };
        match control {
            Control::Close => toplevel.send_close(),
            Control::Maximise => self.toggle_maximise(window),
            // Waits for the dock (Control::enabled).
            Control::Minimise => {}
        }
    }

    /// Maximises a window that is not, or is not about to be, and restores one that is.
    pub fn toggle_maximise(&mut self, window: &Window) {
        let Some(toplevel) = window.toplevel() else { return };
        if toplevel.with_pending_state(|s| s.states.contains(xdg_toplevel::State::Maximized)) {
            self.restore(window);
        } else {
            self.maximise(window);
        }
    }

    /// Where a maximised window's content goes: the screen below the top bar, and below the
    /// window's own bar when it has one.
    fn work_area(&self, window: &Window) -> Rectangle<i32, Logical> {
        let area = self.screen_area();
        let top = if window.toplevel().is_some_and(frame::wanted) { BAR } else { 0 };
        Rectangle::new((area.loc.x, area.loc.y + top).into(), (area.size.w, area.size.h - top).into())
    }

    /// Asks the client to fill the work area. The window moves there when the client takes the
    /// state on (`lay_out`).
    pub fn maximise(&mut self, window: &Window) {
        let Some(toplevel) = window.toplevel() else { return };
        let surface = toplevel.wl_surface().clone();
        if !self.laid_out_maximised.contains(&surface) && !self.restore_to.contains_key(&surface) {
            if let Some(loc) = self.space.element_location(window) {
                self.restore_to.insert(surface, Rectangle::new(loc, window.geometry().size));
            }
        }
        let area = self.work_area(window);
        toplevel.with_pending_state(|s| {
            s.states.set(xdg_toplevel::State::Maximized);
            s.size = Some(area.size);
        });
        if toplevel.is_initial_configure_sent() {
            toplevel.send_pending_configure();
        }
    }

    /// Asks the client for its size from before it was maximised. The window moves back when the
    /// client lets the state go (`lay_out`).
    pub fn restore(&mut self, window: &Window) {
        let Some(toplevel) = window.toplevel() else { return };
        let before = self.restore_to.get(toplevel.wl_surface()).copied();
        toplevel.with_pending_state(|s| {
            s.states.unset(xdg_toplevel::State::Maximized);
            s.size = before.map(|r| r.size);
        });
        if toplevel.is_initial_configure_sent() {
            toplevel.send_pending_configure();
        }
    }

    /// After a commit: lays a window out as the state its client committed says. The window moves
    /// when the client takes maximised on or lets it go, never before, so the screen never shows a
    /// state in a place it does not belong to.
    pub fn lay_out(&mut self, window: &Window) {
        let Some(toplevel) = window.toplevel() else { return };
        let surface = toplevel.wl_surface().clone();
        if !self.placed.contains(&surface) {
            return;
        }
        // Being resized: the sides not dragged stay where they were, at whatever size the client
        // committed, until it lets the resizing state go.
        if let Some(resizing) = self.resizing.get(&surface) {
            let size = window.geometry().size;
            let Rectangle { loc, size: before } = resizing.initial;
            let to = Point::from((
                if resizing.edges.left { loc.x + before.w - size.w } else { loc.x },
                if resizing.edges.top { loc.y + before.h - size.h } else { loc.y },
            ));
            if self.space.element_location(window) != Some(to) {
                self.space.map_element(window.clone(), to, false);
            }
            if !resizing.held && !toplevel.current_state().states.contains(xdg_toplevel::State::Resizing) {
                self.resizing.remove(&surface);
            }
            self.request_redraw();
            return;
        }
        if frame::maximised(toplevel) {
            let area = self.work_area(window);
            if self.space.element_location(window) != Some(area.loc) {
                self.space.map_element(window.clone(), area.loc, false);
                self.refresh_hover();
            }
            self.laid_out_maximised.insert(surface);
        } else if self.laid_out_maximised.remove(&surface) {
            // Back where it was; a window that started maximised was never anywhere else, so it is
            // centred, at the size its client chose.
            let to = match self.restore_to.remove(&surface) {
                Some(before) => before.loc,
                None => self.centred(window),
            };
            self.space.map_element(window.clone(), to, false);
            self.refresh_hover();
        }
    }

    /// Recomputes which controls the pointer is over, after windows moved under a still pointer.
    fn refresh_hover(&mut self) {
        if let Some(pointer) = self.seat.get_pointer() {
            self.update_hover(pointer.current_location());
        }
    }

    /// A window went away: forgets it, and when it held the keyboard, the window on top takes it.
    pub fn window_closed(&mut self, surface: &WlSurface) {
        let window = self.space.elements().find(|w| w.toplevel().is_some_and(|t| t.wl_surface() == surface)).cloned();
        if let Some(window) = window {
            self.space.unmap_elem(&window);
        }
        self.placed.remove(surface);
        self.frames.remove(surface);
        self.restore_to.remove(surface);
        self.laid_out_maximised.remove(surface);
        self.resizing.remove(surface);
        self.buffer_kinds.remove(surface);
        self.refresh_hover();
        let focus = self.seat.get_keyboard().and_then(|k| k.current_focus());
        if focus.as_ref().is_none_or(|f| f == surface || !f.is_alive()) {
            let top = self
                .space
                .elements()
                .rev()
                .find(|w| w.toplevel().is_some_and(|t| self.placed.contains(t.wl_surface())))
                .cloned();
            self.focus_window(top.as_ref(), SERIAL_COUNTER.next_serial());
        }
        self.request_redraw();
    }

    /// The placed window whose toplevel surface is `surface`.
    pub fn window_for(&self, surface: &WlSurface) -> Option<Window> {
        self.space
            .elements()
            .find(|w| w.toplevel().is_some_and(|t| t.wl_surface() == surface) && self.placed.contains(surface))
            .cloned()
    }
}

/// A toplevel's title, or nothing.
fn title(surface: &WlSurface) -> String {
    with_states(surface, |states| {
        states
            .data_map
            .get::<XdgToplevelSurfaceData>()
            .and_then(|d| d.lock().ok()?.title.clone())
    })
    .unwrap_or_default()
}

/// A toplevel's app_id, or nothing.
fn app_id(surface: &WlSurface) -> String {
    with_states(surface, |states| {
        states
            .data_map
            .get::<XdgToplevelSurfaceData>()
            .and_then(|d| d.lock().ok()?.app_id.clone())
    })
    .unwrap_or_default()
}

#[derive(Default)]
pub struct ClientState {
    pub compositor_state: CompositorClientState,
}

impl ClientData for ClientState {
    fn initialized(&self, _client_id: ClientId) {}
    fn disconnected(&self, _client_id: ClientId, _reason: DisconnectReason) {}
}
