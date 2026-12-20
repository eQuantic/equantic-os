//! The compositor's state: Wayland globals, windows and their frames, the seat and the screen, and
//! the frame loop that ties them together.

use crate::{
    apps::Apps,
    cursor,
    dock::{self, AppKey, Dock},
    frame::{self, BAR, Control, Frame},
    glass::{Glass, GlassElement, Pane},
    marks,
    screen::Screen,
    shape::{self, Clipped, Painted, Shaders},
    text,
    topbar::{self, TopBar},
};
use eqos_chrome::{
    Colour, Picture, Text, assist, bar, elevation,
    glass::Tint,
    menu::{self as window_menu, Choice},
    snap::{self, Sides, Target},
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
        calloop::{
            EventLoop, Interest, LoopHandle, Mode as CalloopMode, PostAction, RegistrationToken,
            generic::Generic,
            timer::{TimeoutAction, Timer},
        },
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
    /// What a frame is made of, front to back: the pointer, the top bar, the front window's popups
    /// and the dock, then each window from the top down (its popups, its surfaces, its bar, its edge,
    /// its shadow), then what is drawn on the desktop itself (the label). Pictures the compositor
    /// draws (the pointer, text, bars) are Memory; a framed window's surfaces are Clipped to its
    /// corners; its edge and shadow are Shaders.
    pub FrameElement<=GlesRenderer>;
    Memory=MemoryRenderBufferRenderElement<GlesRenderer>,
    Surface=WaylandSurfaceRenderElement<GlesRenderer>,
    Clipped=Clipped,
    Shader=PixelShaderElement,
    Glass=GlassElement,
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
    /// The dock, and the tile whose target is there.
    Dock(Option<usize>),
    /// A client's surface, and where the surface's origin is.
    Client(Window, WlSurface, Point<f64, Logical>),
    /// A framed window's grip: the band of a side, or a corner's L, and the sides it moves.
    Grip(Window, Edges),
    /// The snap assist's card, and the choice whose pill is there.
    Assist(Option<AssistChoice>),
    /// The window menu, and the choice whose row or tile is there.
    Menu(Option<Choice>),
}

/// The window menu, open on a window: the windows right behind it and their names, where its
/// window's maximise control is, and the menu as drawn.
struct WindowMenu {
    window: WlSurface,
    /// Its window's name, and the windows right behind it, front first, with their names.
    name: String,
    behind: Vec<WlSurface>,
    names: Vec<String>,
    /// The maximise control's top-left corner, which the menu hangs under.
    control: Point<i32, Logical>,
    /// Whether the pointer has been on the menu or its control since it opened: one opened by
    /// Super Z waits for the pointer before it lingers, so that it does not close on the way.
    entered: bool,
    look: window_menu::Look,
    rect: Rectangle<i32, Logical>,
    buffer: MemoryRenderBuffer,
    choices: Vec<(Choice, Rectangle<i32, Logical>)>,
    /// Where the choice under the pointer puts each window, outlined.
    previews: Vec<(MemoryRenderBuffer, Rectangle<i32, Logical>)>,
    shadow: Option<Painted>,
}

/// The pointer rests this long on a maximise control before the window menu opens, and the menu
/// stays this long after the pointer leaves it: board 20's 400 and 300 ms.
const MENU_REST: Duration = Duration::from_millis(400);
const MENU_LINGER: Duration = Duration::from_millis(300);

/// A pill of the snap assist's card: a window to fill the free half, or "Not now".
#[derive(Clone, Debug, PartialEq)]
pub enum AssistChoice {
    Window(WlSurface),
    NotNow,
}

/// The snap assist, open once a window has snapped to a half: the free half dimmed, and a card in it
/// offering the other windows.
struct Assist {
    /// The window that snapped, and the half left free.
    snapped: WlSurface,
    side: Target,
    /// The windows offered, in the card's order, and their names.
    windows: Vec<WlSurface>,
    names: Vec<String>,
    /// The free half, and what dims it.
    half: Rectangle<i32, Logical>,
    dim: MemoryRenderBuffer,
    /// The card's picture and place, and its pills' places on the screen.
    card: MemoryRenderBuffer,
    card_rect: Rectangle<i32, Logical>,
    items: Vec<Rectangle<i32, Logical>>,
    not_now: Rectangle<i32, Logical>,
}

/// A window being resized: the sides moved, and its content where the drag began.
pub struct Resizing {
    pub edges: Edges,
    pub initial: Rectangle<i32, Logical>,
    /// The button is down. After it comes up, the window is kept here until its client lets the
    /// resizing state go, so that its last sizes are laid out like the others.
    pub held: bool,
    /// The window across the shared edge, resized with this one: it gives up the room this one takes.
    pub link: Option<WlSurface>,
}

/// How far a side moved, for a window whose side `near` (left or top) or far one was dragged from a
/// size of `initial` to `size`: positive to the right or down.
fn side_shift(near: bool, initial: i32, size: i32) -> i32 {
    if near { initial - size } else { size - initial }
}

/// The smallest a framed window's content is made: room for its bar's three controls and a title,
/// and a strip of content below.
const MIN_SIZE: (i32, i32) = (160, 80);

/// The line that lights a grip up: 2 px of accent-300 (Foundations), over the frame's edge and the
/// pixel outside it.
const GRIP_LINE: i32 = 2;
const GRIP_COLOUR: Colour = Colour::rgb(0x66, 0xa9, 0xea);

/// A window dragged by its bar.
struct Drag {
    surface: WlSurface,
    /// Where the press was.
    press: Point<f64, Logical>,
    /// The pointer from the window's content's top-left corner.
    offset: Point<f64, Logical>,
    /// The window follows the pointer: it was never snapped or maximised, or it was dragged out.
    free: bool,
    /// Dragged out of a snap or maximise, and waiting for its client to take its own size back on:
    /// it stays where it is until then.
    waiting: bool,
}

/// Where a window dragged out of a snap or maximise goes once its client takes its own size back on:
/// under the pointer, with the point of its bar the pointer held kept in proportion.
struct DragOut {
    /// The fraction of the window's width the pointer held, and how far below the content's top.
    fraction: f64,
    offset_y: f64,
    /// Where the pointer was last.
    pointer: Point<f64, Logical>,
}

/// The snap target under a dragged window's pointer: its timer until it arms, and its preview once
/// it has, with the target's rectangle.
struct Aim {
    target: Target,
    timer: Option<RegistrationToken>,
    preview: Option<(MemoryRenderBuffer, Rectangle<i32, Logical>)>,
}

/// The lines a dragged window's sides are pulled onto: a vertical one at an x, a horizontal one at a y.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Guides {
    x: Option<i32>,
    y: Option<i32>,
}

/// The first press of a possible double-click on a bar.
struct BarPress {
    surface: WlSurface,
    time: u32,
    at: Point<f64, Logical>,
}

pub struct State {
    pub start: Instant,
    /// The event loop's handle, for timers.
    handle: LoopHandle<'static, State>,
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
    /// The glass under the top bar, the dock and the snap assist's card: none where its shaders do
    /// not compile, and those surfaces are then the solid fallback.
    glass: Option<Glass>,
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
    /// What apps are called.
    apps: Apps,
    /// The dock, and what was last reported of it: its apps' names.
    dock: Dock,
    reported_dock: Option<Vec<String>>,
    /// The tile the pointer is over, and the app whose tile the button is down on.
    dock_hover: Option<usize>,
    pub dock_pressed: Option<AppKey>,
    /// The app each placed window belongs to, following its client's app_id.
    window_apps: HashMap<WlSurface, AppKey>,
    /// Minimised windows, out of the space, each with where its content was: the newest last.
    minimised: Vec<(Window, Point<i32, Logical>)>,
    /// Windows snapped to a half or a quarter, or asked to be, and their target.
    snaps: HashMap<WlSurface, Target>,
    /// Windows laid out snapped, after their client took the target's size on, and the target they
    /// are shown at until their client takes another size on.
    laid_out_snapped: HashMap<WlSurface, Target>,
    /// The window being dragged by its bar.
    drag: Option<Drag>,
    /// Windows dragged out of a snap or maximise, waiting for their own size.
    drag_outs: HashMap<WlSurface, DragOut>,
    /// The snap target under the dragged window's pointer, and what was last reported of its preview.
    aim: Option<Aim>,
    reported_preview: Option<(Target, Rectangle<i32, Logical>)>,
    /// The lines a dragged window's sides were pulled onto, a vertical and a horizontal one, and what
    /// was last reported of them.
    guides: Guides,
    reported_guides: Guides,
    /// The guides' pictures, vertical and across, for the work area they span.
    guide_pictures: Option<(Rectangle<i32, Logical>, MemoryRenderBuffer, MemoryRenderBuffer)>,
    /// The window a drag snapped to a half, whose snap assist opens once it shows there; the snap
    /// assist; and what was last reported of it.
    assist_after: Option<WlSurface>,
    assist: Option<Assist>,
    reported_assist: Option<(Target, Vec<String>)>,
    /// The window menu; the timer that opens it once the pointer rested on a window's maximise
    /// control, with that window; the one that closes it after the pointer left; and what was last
    /// reported of it.
    menu: Option<WindowMenu>,
    menu_rest: Option<(WlSurface, RegistrationToken)>,
    menu_linger: Option<RegistrationToken>,
    reported_menu: Option<(String, Option<Choice>)>,
    /// The tints the glass surfaces were last reported with, and the timer that wakes the frame loop
    /// when a backdrop is due to be read again.
    reported_tints: HashMap<&'static str, Tint>,
    tint_timer: Option<RegistrationToken>,
    /// Pointer motion from input since the last reported position.
    pub pointer_moved: bool,
    /// Alt, Ctrl, Shift and the logo key as last reported: down or not.
    pub modifiers: [bool; 4],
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
    minimised: bool,
    /// The target it is snapped to.
    snapped: Option<Target>,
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
    /// The names of the dock's apps.
    dock: Option<Vec<String>>,
    /// The snap preview: its target and the target's rectangle.
    preview: Option<(Target, Rectangle<i32, Logical>)>,
    /// The guides shown.
    guides: Guides,
    /// The snap assist shown: its free half and the names it offers.
    assist: Option<(Target, Vec<String>)>,
    /// The window menu shown: its window's app_id and the choice under the pointer.
    menu: Option<(String, Option<Choice>)>,
    /// The glass surfaces shown, with the tint each is drawn with.
    tints: Vec<(&'static str, Tint)>,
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
        // What a window can be asked for: maximised and minimised. Smithay's default also offers full
        // screen and a window menu, which the compositor does not do yet, and a client hides what is
        // not offered (xdg_toplevel.wm_capabilities).
        let xdg_shell_state = XdgShellState::new_with_capabilities::<Self>(
            &dh,
            [xdg_toplevel::WmCapabilities::Maximize, xdg_toplevel::WmCapabilities::Minimize],
        );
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
        let glass = Glass::compile(&mut screen.renderer)
            .map_err(|e| tracing::warn!("glass: {e}; the shell's surfaces stay solid"))
            .ok();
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
            handle: handle.clone(),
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
            glass,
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
            apps: Apps::default(),
            dock: Dock::new(),
            reported_dock: None,
            dock_hover: None,
            dock_pressed: None,
            window_apps: HashMap::new(),
            minimised: Vec::new(),
            snaps: HashMap::new(),
            laid_out_snapped: HashMap::new(),
            drag: None,
            drag_outs: HashMap::new(),
            aim: None,
            reported_preview: None,
            guides: Guides::default(),
            reported_guides: Guides::default(),
            guide_pictures: None,
            assist_after: None,
            assist: None,
            reported_assist: None,
            menu: None,
            menu_rest: None,
            menu_linger: None,
            reported_menu: None,
            reported_tints: HashMap::new(),
            tint_timer: None,
            pointer_moved: false,
            modifiers: [false; 4],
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
        self.update_dock();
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
        let dock_rect = self.dock_rect();
        let front = self.top_window();
        let area = self.screen_area();
        if self.guides != Guides::default() && self.guide_pictures.as_ref().is_none_or(|(a, ..)| *a != area) {
            let vertical = text::buffer(&snap::guide(area.size.h, true));
            let across = text::buffer(&snap::guide(area.size.w, false));
            self.guide_pictures = Some((area, vertical, across));
        }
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
        // The window menu, above everything but the top bar and the pointer, on its glass and its
        // shadow.
        let mut menu_pane = None;
        if let Some(m) = self.menu.as_ref() {
            menu_pane = Some(elements.len());
            elements.push(FrameElement::Memory(MemoryRenderBufferRenderElement::from_buffer(
                renderer,
                m.rect.loc.to_f64().to_physical(1.0),
                &m.buffer,
                None,
                None,
                None,
                Kind::Unspecified,
            )?));
            if let Some(shadow) = m.shadow.as_ref() {
                elements.push(FrameElement::Shader(shadow.element().clone()));
            }
        }
        // The surfaces on glass: where each picture is in the frame, and its pane.
        let width = self.screen.mode.size.w;
        let mut panes: Vec<(usize, Pane)> = menu_pane
            .zip(self.menu.as_ref())
            .map(|(at, m)| (at, Pane { name: "window-menu", rect: m.rect, radius: window_menu::RADIUS, material: window_menu::MATERIAL, adaptive: false }))
            .into_iter()
            .collect();
        panes.push((1, Pane {
            name: "top-bar",
            rect: Rectangle::from_size((width, topbar::HEIGHT).into()),
            radius: 0.0,
            material: topbar::MATERIAL,
            adaptive: true,
        }));
        // The front window's popups, above the dock: a menu may reach past its window into the dock's
        // band. Every other window's stay with their window, under the windows above it.
        if let Some(window) = front.as_ref() {
            if let Some(loc) = self.space.element_location(window) {
                elements.extend(popup_elements(renderer, window, loc));
            }
        }
        // The dock, above every window, and the label naming the tile under the pointer above it.
        if let Some(rect) = dock_rect {
            if let Some((buffer, label)) = self.dock.label(rect) {
                let material = dock::MATERIAL;
                let pane = Pane { name: "dock-label", rect: label, radius: dock::LABEL_RADIUS, material, adaptive: true };
                panes.push((elements.len(), pane));
                elements.push(FrameElement::Memory(MemoryRenderBufferRenderElement::from_buffer(
                    renderer,
                    label.loc.to_f64().to_physical(1.0),
                    buffer,
                    None,
                    None,
                    None,
                    Kind::Unspecified,
                )?));
            }
            let pane = Pane { name: "dock", rect, radius: dock::RADIUS, material: dock::MATERIAL, adaptive: true };
            panes.push((elements.len(), pane));
            elements.push(FrameElement::Memory(MemoryRenderBufferRenderElement::from_buffer(
                renderer,
                rect.loc.to_f64().to_physical(1.0),
                &self.dock.buffer,
                None,
                None,
                None,
                Kind::Unspecified,
            )?));
        }
        // The guides of a dragged window's pulled sides, above every window, across the work area.
        if self.guides != Guides::default() {
            if let Some((_, vertical, across)) = self.guide_pictures.as_ref() {
                let glow = snap::GUIDE_GLOW;
                let lines = [
                    self.guides.x.map(|x| (vertical, Point::<i32, Logical>::from((x - glow, area.loc.y)))),
                    self.guides.y.map(|y| (across, Point::<i32, Logical>::from((area.loc.x, y - glow)))),
                ];
                for (buffer, at) in lines.into_iter().flatten() {
                    elements.push(FrameElement::Memory(MemoryRenderBufferRenderElement::from_buffer(
                        renderer,
                        at.to_f64().to_physical(1.0),
                        buffer,
                        None,
                        None,
                        None,
                        Kind::Unspecified,
                    )?));
                }
            }
        }
        // The snap assist: its card, and the free half dimmed under it, above every window.
        if let Some(a) = self.assist.as_ref() {
            let material = assist::MATERIAL;
            // Its own fill at 85 % keeps its ink light over anything.
            let pane = Pane { name: "snap-assist", rect: a.card_rect, radius: assist::RADIUS, material, adaptive: false };
            panes.push((elements.len(), pane));
            for (buffer, at, size) in [(&a.card, a.card_rect.loc, None), (&a.dim, a.half.loc, Some(a.half.size))] {
                elements.push(FrameElement::Memory(MemoryRenderBufferRenderElement::from_buffer(
                    renderer,
                    at.to_f64().to_physical(1.0),
                    buffer,
                    None,
                    None,
                    size,
                    Kind::Unspecified,
                )?));
            }
        }
        // Where the window menu's choice under the pointer puts each window, above every window.
        if let Some(m) = self.menu.as_ref() {
            for (buffer, rect) in &m.previews {
                elements.push(FrameElement::Memory(MemoryRenderBufferRenderElement::from_buffer(
                    renderer,
                    rect.loc.to_f64().to_physical(1.0),
                    buffer,
                    None,
                    None,
                    None,
                    Kind::Unspecified,
                )?));
            }
        }
        // The snap preview, under the window being dragged, which is the front one, and above the
        // others.
        let mut preview = match self.aim.as_ref().and_then(|a| a.preview.as_ref()) {
            Some((buffer, rect)) => Some(FrameElement::Memory(MemoryRenderBufferRenderElement::from_buffer(
                renderer,
                (rect.loc + Point::from((snap::PREVIEW_INSET, snap::PREVIEW_INSET))).to_f64().to_physical(1.0),
                buffer,
                None,
                None,
                None,
                Kind::Unspecified,
            )?)),
            None => None,
        };
        for (i, window) in self.space.elements().rev().enumerate() {
            if i > 0 {
                elements.extend(preview.take());
            }
            let Some(loc) = self.space.element_location(window) else { continue };
            let Some(toplevel) = window.toplevel() else { continue };
            let surface = toplevel.wl_surface();
            let geometry = window.geometry();
            let origin = (loc - geometry.loc).to_physical(1);
            // Its popups, above all of it, and never cut: a menu may reach past the window.
            if front.as_ref() != Some(window) {
                elements.extend(popup_elements(renderer, window, loc));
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
        elements.extend(preview.take());
        elements.push(FrameElement::Memory(label));
        // Each glass surface's backdrop, drawn from what is behind its picture and put just behind
        // it: from the back, so that an insertion leaves the places still to come where they are.
        let mut news = (false, None);
        if let Some(glass) = self.glass.as_mut() {
            panes.sort_by_key(|(at, _)| std::cmp::Reverse(*at));
            for (at, pane) in &panes {
                match glass.element(renderer, pane, &elements[at + 1..], DESKTOP) {
                    Ok(element) => elements.insert(at + 1, FrameElement::Glass(element)),
                    Err(e) => tracing::warn!("the glass under the {}: {e}", pane.name),
                }
            }
            glass.keep_only(&panes.iter().map(|(_, pane)| pane.name).collect::<Vec<_>>());
            news = glass.take_news();
        }
        // A tint read anew is drawn in the next frame; a backdrop due to be read wakes the loop.
        if news.0 {
            self.request_redraw();
        }
        if let Some(due) = news.1 {
            self.read_tints_at(due);
        }

        let pointer = self.pointer_moved.then(|| location.to_i32_round());
        self.pointer_moved = false;
        let top = self.top_bar.look().map(|l| (l.app.clone(), l.clock.clone()));
        let dock = self.dock.look().map(|l| l.tiles.iter().map(|t| t.name.clone()).collect());
        let held = self.moving.iter().cloned().chain(self.resizing.iter().filter(|(_, r)| r.held).map(|(s, _)| s.clone()));
        let preview = self.aim.as_ref().and_then(|a| a.preview.as_ref().map(|(_, rect)| (a.target, *rect)));
        let guides = self.guides;
        let assist = self.assist.as_ref().map(|a| (a.side, a.names.clone()));
        let menu = self.menu.as_ref().map(|m| (app_id(&m.window), m.look.hover));
        let mut tints: Vec<(&'static str, Tint)> = self.top_bar.look().map(|l| ("top-bar", l.tint)).into_iter().collect();
        if let Some(look) = self.dock.look().filter(|l| !l.tiles.is_empty()) {
            tints.push(("dock", look.tint));
            tints.extend(self.dock.label_tint().filter(|_| look.hover.is_some()).map(|t| ("dock-label", t)));
        }
        let shown = Shown { windows: self.snapshot(), held: held.collect(), pointer, top, dock, preview, guides, assist, tints, menu };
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
            Some(surface) => self.apps.name(&app_id(&surface), &title(&surface)),
            None => String::new(),
        };
        let glass = self.glass.is_some();
        let tint = self.glass.as_ref().and_then(|g| g.tint("top-bar")).unwrap_or(topbar::MATERIAL.resting());
        let look = topbar::Look { width: self.screen.mode.size.w, app, clock: self.top_bar.clock.clone(), glass, tint };
        self.top_bar.update(look, &mut self.fonts);
    }

    /// Brings the dock up to the open apps, the tile under the pointer and the one held down. A tile
    /// is named by the app's desktop entry, or else by the title of its window on top.
    fn update_dock(&mut self) {
        let mut tiles = Vec::with_capacity(self.dock.apps.len());
        for key in self.dock.apps.clone() {
            let Some(window) = self.front_window(&key) else { continue };
            let Some(surface) = window.toplevel().map(|t| t.wl_surface().clone()) else { continue };
            let (id, title) = (app_id(&surface), title(&surface));
            let name = self.apps.name(&id, &title);
            let colour = dock::colour_for(&key.colour_seed());
            tiles.push(dock::Tile { name, colour, running: true });
        }
        let pressed = self.dock_pressed.as_ref().and_then(|key| self.dock.apps.iter().position(|k| k == key));
        let tint = |name| self.glass.as_ref().and_then(|g| g.tint(name)).unwrap_or(dock::MATERIAL.resting());
        let (glass, dock_tint, label_tint) = (self.glass.is_some(), tint("dock"), tint("dock-label"));
        let look = dock::Look { tiles, hover: self.dock_hover, pressed, glass, tint: dock_tint };
        self.dock.update(look, label_tint, &mut self.fonts);
    }

    /// Where the dock is on the screen: none while it has no tiles.
    fn dock_rect(&self) -> Option<Rectangle<i32, Logical>> {
        dock::rect(self.screen.mode.size.to_logical(1), self.dock.apps.len())
    }

    /// An app's window in front: its window highest in the stack, or else the one minimised last.
    fn front_window(&self, key: &AppKey) -> Option<Window> {
        let belongs = |w: &Window| w.toplevel().is_some_and(|t| self.window_apps.get(t.wl_surface()) == Some(key));
        self.space
            .elements()
            .rev()
            .find(|w| belongs(w))
            .or_else(|| self.minimised.iter().rev().map(|(w, _)| w).find(|w| belongs(w)))
            .cloned()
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

    /// Every placed window, as the screen will show it: in the space, or minimised where it was.
    fn snapshot(&self) -> Vec<(WlSurface, Report)> {
        let shown = self.space.elements().filter_map(|w| Some((w, self.space.element_location(w)?, false)));
        let minimised = self.minimised.iter().map(|(w, loc)| (w, *loc, true));
        shown
            .chain(minimised)
            .filter_map(|(w, loc, minimised)| {
                let toplevel = w.toplevel()?;
                let surface = toplevel.wl_surface().clone();
                if !self.placed.contains(&surface) {
                    return None;
                }
                let report = Report {
                    app_id: marks::clean(&app_id(&surface)),
                    geometry: Rectangle::new(loc, w.geometry().size),
                    buffer: self.buffer_kinds.get(&surface).copied().unwrap_or("none"),
                    decoration: if frame::wanted(toplevel) { "server" } else { "client" },
                    maximised: frame::maximised(toplevel),
                    minimised,
                    snapped: self.laid_out_snapped.get(&surface).copied(),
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
                Some(before) if before.minimised != now.minimised => {
                    if now.minimised { "MINIMISED" } else { "UNMINIMISED" }
                }
                Some(before) if now.snapped.is_some() && before.snapped != now.snapped => "SNAPPED",
                Some(before) if before.maximised != now.maximised => {
                    if now.maximised { "MAXIMISED" } else { "RESTORED" }
                }
                Some(before) if before.snapped.is_some() && now.snapped.is_none() => "UNSNAPPED",
                Some(before) if before.geometry.size != now.geometry.size => "RESIZED",
                Some(before) if before.geometry.loc != now.geometry.loc => "MOVED",
                Some(_) => continue,
            };
            let target = now.snapped.filter(|_| what == "SNAPPED").map(|t| format!(" target={}", t.name())).unwrap_or_default();
            marks::mark(&format!("EQUANTICOS_WINDOW_{what} app_id={}{target} geometry={}", now.app_id, now.geometry()));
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
        if shown.dock.is_some() && shown.dock != self.reported_dock {
            if let Some(names) = &shown.dock {
                let names: Vec<String> = names.iter().map(|n| marks::clean(n)).collect();
                marks::mark(&format!("EQUANTICOS_DOCK apps=\"{}\"", names.join(", ")));
            }
            self.reported_dock = shown.dock;
        }
        for (name, tint) in &shown.tints {
            if self.reported_tints.get(name) != Some(tint) {
                let Colour { r, g, b, a } = tint.fill;
                marks::mark(&format!(
                    "EQUANTICOS_GLASS surface={name} ink={} fill=#{r:02x}{g:02x}{b:02x}@{a:.2}",
                    tint.ink.name()
                ));
            }
        }
        // A surface no longer shown is reported again when it comes back.
        self.reported_tints = shown.tints.iter().copied().collect();
        if shown.menu != self.reported_menu {
            match (&shown.menu, &self.reported_menu) {
                (Some((id, hover)), before) => {
                    if before.as_ref().is_none_or(|(b, _)| b != id) {
                        marks::mark(&format!("EQUANTICOS_WINDOW_MENU app_id={} shown", marks::clean(id)));
                    }
                    if let Some(choice) = hover.filter(|h| before.as_ref().is_none_or(|(_, b)| b != &Some(*h))) {
                        marks::mark(&format!("EQUANTICOS_WINDOW_MENU app_id={} hover={}", marks::clean(id), choice.name()));
                    }
                }
                (None, _) => marks::mark("EQUANTICOS_WINDOW_MENU closed"),
            }
            self.reported_menu = shown.menu;
        }
        if shown.assist != self.reported_assist {
            match &shown.assist {
                Some((side, names)) => {
                    let names: Vec<String> = names.iter().map(|n| marks::clean(n)).collect();
                    marks::mark(&format!("EQUANTICOS_SNAP_ASSIST side={} apps=\"{}\"", side.name(), names.join(", ")));
                }
                None => marks::mark("EQUANTICOS_SNAP_ASSIST closed"),
            }
            self.reported_assist = shown.assist;
        }
        if shown.guides != self.reported_guides {
            if shown.guides != Guides::default() {
                let at = |v: Option<i32>| v.map_or("none".to_string(), |v| v.to_string());
                marks::mark(&format!("EQUANTICOS_GUIDES x={} y={}", at(shown.guides.x), at(shown.guides.y)));
            }
            self.reported_guides = shown.guides;
        }
        if shown.preview != self.reported_preview {
            if let Some((target, rect)) = shown.preview {
                let Rectangle { loc, size } = rect;
                marks::mark(&format!(
                    "EQUANTICOS_SNAP_PREVIEW target={} geometry={},{},{}x{}",
                    target.name(),
                    loc.x,
                    loc.y,
                    size.w,
                    size.h
                ));
            }
            self.reported_preview = shown.preview;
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
                "EQUANTICOS_COMPOSITOR_READY output={} mode={}x{}@{} socket={} renderer={} session={} glass={}",
                self.screen.connector_name,
                mode.size.w,
                mode.size.h,
                (mode.refresh + 500) / 1000,
                crate::SOCKET_NAME,
                self.screen.renderer_name,
                // The logind session its unit opened, which libseat took the devices through.
                std::env::var("XDG_SESSION_ID").unwrap_or_else(|_| "none".into()),
                // Blurred, or the solid fallback where the glass's shaders did not compile.
                if self.glass.is_some() { "blur" } else { "solid" }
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

    /// Places a window the first time it has a size: the framed window, bar included, centred in the
    /// work area, raised, and given the keyboard. Its app gets a tile in the dock, after the others,
    /// unless it has one.
    pub fn place_if_new(&mut self, window: &Window) {
        let Some(toplevel) = window.toplevel() else { return };
        let surface = toplevel.wl_surface().clone();
        let size = window.geometry().size;
        if self.placed.contains(&surface) || size.w <= 0 || size.h <= 0 {
            return;
        }
        self.space.map_element(window.clone(), self.centred(window), true);
        let key = AppKey::of(&app_id(&surface), &surface);
        if !self.dock.apps.contains(&key) {
            self.dock.apps.push(key.clone());
            // The dock grew under a pointer that may be on it.
            self.hover_stale = true;
        }
        self.window_apps.insert(surface.clone(), key);
        self.placed.insert(surface);
        self.focus_window(Some(window), SERIAL_COUNTER.next_serial());
    }

    /// The work area: the screen below the top bar and above the dock's reserve. Windows are placed
    /// in it and maximised to it.
    fn screen_area(&self) -> Rectangle<i32, Logical> {
        let screen = self.screen.mode.size;
        let height = screen.h - topbar::HEIGHT - dock::RESERVED;
        Rectangle::new((0, topbar::HEIGHT).into(), (screen.w, height).into())
    }

    /// Where `window`'s content goes for the framed window, bar included, to be centred in the work
    /// area, with its own bar in that area.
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

    /// What is under `pos`: the top bar, then the front window's popups, then the dock, then windows
    /// from the top down, each window's popups, then its bar, then its content, so a position on a
    /// bar is never a window's below it. A framed window is hit only on its shape: a corner cut away
    /// is the desktop's, or the window's below.
    pub fn hit(&self, pos: Point<f64, Logical>) -> Option<Hit> {
        if pos.y < f64::from(topbar::HEIGHT) {
            return Some(Hit::TopBar);
        }
        if let Some(m) = self.menu.as_ref().filter(|m| m.rect.to_f64().contains(pos)) {
            return Some(Hit::Menu(m.choices.iter().find(|(_, r)| r.to_f64().contains(pos)).map(|(c, _)| *c)));
        }
        let placed = || {
            self.space.elements().rev().filter_map(|window| {
                let toplevel = window.toplevel().filter(|t| self.placed.contains(t.wl_surface()))?;
                let loc = self.space.element_location(window)?;
                Some((window, toplevel, loc))
            })
        };
        let client = |window: &Window, loc: Point<i32, Logical>, kind| {
            let origin = (loc - window.geometry().loc).to_f64();
            window
                .surface_under(pos - origin, kind | WindowSurfaceType::SUBSURFACE)
                .map(|(surface, at)| Hit::Client(window.clone(), surface, at.to_f64() + origin))
        };
        // The front window's popups first, as they are drawn: above the dock.
        if let Some(hit) = placed().next().and_then(|(window, _, loc)| client(window, loc, WindowSurfaceType::POPUP)) {
            return Some(hit);
        }
        if let Some(a) = self.assist.as_ref().filter(|a| a.card_rect.to_f64().contains(pos)) {
            let on = |r: &Rectangle<i32, Logical>| r.to_f64().contains(pos);
            let choice = a
                .items
                .iter()
                .zip(&a.windows)
                .find(|(r, _)| on(r))
                .map(|(_, w)| AssistChoice::Window(w.clone()))
                .or_else(|| on(&a.not_now).then_some(AssistChoice::NotNow));
            return Some(Hit::Assist(choice));
        }
        if let Some(rect) = self.dock_rect().filter(|r| r.to_f64().contains(pos)) {
            let at = pos - rect.loc.to_f64();
            return Some(Hit::Dock(dock::tile_at(self.dock.apps.len(), at.x.floor() as i32, at.y.floor() as i32)));
        }
        for (window, toplevel, loc) in placed() {
            let geometry = window.geometry();
            if let Some(hit) = client(window, loc, WindowSurfaceType::POPUP) {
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
            if let Some(hit) = client(window, loc, WindowSurfaceType::TOPLEVEL) {
                return Some(hit);
            }
        }
        None
    }

    /// The client surface under `pos`, for the pointer's focus: none over a bar.
    pub fn surface_under(&self, pos: Point<f64, Logical>) -> Option<(WlSurface, Point<f64, Logical>)> {
        match self.hit(pos)? {
            Hit::Client(_, surface, origin) => Some((surface, origin)),
            Hit::Bar(..) | Hit::TopBar | Hit::Dock(_) | Hit::Grip(..) | Hit::Assist(_) | Hit::Menu(_) => None,
        }
    }

    /// The control whose target is under `pos`, and its window.
    pub fn control_under(&self, pos: Point<f64, Logical>) -> Option<(Window, Control)> {
        match self.hit(pos)? {
            Hit::Bar(window, Some(control)) => Some((window, control)),
            _ => None,
        }
    }

    /// Notes which window's controls the pointer is over, whose glyphs then show, the grip it is
    /// on, and the dock's tile under it, which rises.
    pub fn update_hover(&mut self, pos: Point<f64, Logical>) {
        let (hover, grip, tile) = match self.hit(pos) {
            Some(Hit::Bar(window, Some(_))) => (window.toplevel().map(|t| t.wl_surface().clone()), None, None),
            // A grip shows only when the pointer is free: not while a window is dragged or a control held.
            Some(Hit::Grip(window, edges)) if self.moving.is_none() && self.pressed.is_none() => {
                (None, window.toplevel().map(|t| (t.wl_surface().clone(), edges)), None)
            }
            // A tile rises under a free pointer, or under the one holding it down.
            Some(Hit::Dock(tile)) if self.moving.is_none() && self.pressed.is_none() && self.resizing.values().all(|r| !r.held) => {
                (None, None, tile)
            }
            _ => (None, None, None),
        };
        if hover != self.hover || grip != self.grip_hover || tile != self.dock_hover {
            self.hover = hover;
            self.grip_hover = grip;
            self.dock_hover = tile;
            self.request_redraw();
        }
        self.rest_on_controls(pos);
    }

    /// The window menu and the pointer: resting 400 ms on a free window's maximise control opens it,
    /// moving off before then does not; once open, it stays while the pointer is on it or on that
    /// control, and closes 300 ms after the pointer left both. The choice under the pointer is lit.
    fn rest_on_controls(&mut self, pos: Point<f64, Logical>) {
        let hit = self.hit(pos);
        let free = self.moving.is_none() && self.pressed.is_none() && self.resizing.values().all(|r| !r.held);
        let resting = match &hit {
            Some(Hit::Bar(window, Some(Control::Maximise))) if free => window.toplevel().map(|t| t.wl_surface().clone()),
            _ => None,
        };
        if self.menu_rest.as_ref().map(|(s, _)| s) != resting.as_ref() {
            if let Some((_, token)) = self.menu_rest.take() {
                self.handle.remove(token);
            }
            if let Some(surface) = resting.clone().filter(|s| self.menu.as_ref().is_none_or(|m| m.window != *s)) {
                let opening = surface.clone();
                let timer = Timer::from_duration(MENU_REST);
                if let Ok(token) = self.handle.insert_source(timer, move |_, _, state| {
                    state.menu_rest = None;
                    state.open_menu(&opening, true);
                    TimeoutAction::Drop
                }) {
                    self.menu_rest = Some((surface, token));
                }
            }
        }
        let Some(m) = self.menu.as_mut() else { return };
        let inside = matches!(hit, Some(Hit::Menu(_))) || resting.as_ref() == Some(&m.window);
        m.entered |= inside;
        let entered = m.entered;
        let lit = m.look.hover;
        if inside {
            if let Some(token) = self.menu_linger.take() {
                self.handle.remove(token);
            }
        } else if entered && self.menu_linger.is_none() {
            let timer = Timer::from_duration(MENU_LINGER);
            self.menu_linger = self
                .handle
                .insert_source(timer, |_, _, state| {
                    state.menu_linger = None;
                    state.close_menu();
                    TimeoutAction::Drop
                })
                .map_err(|e| tracing::warn!("window menu timer: {e}"))
                .ok();
        }
        let hover = match hit {
            Some(Hit::Menu(choice)) => choice,
            _ => None,
        };
        if hover != lit {
            self.set_menu_hover(hover);
        }
    }

    /// The windows right behind `surface`, front first.
    fn behind(&self, surface: &WlSurface) -> Vec<WlSurface> {
        self.space
            .elements()
            .rev()
            .filter_map(|w| w.toplevel().map(|t| t.wl_surface().clone()))
            .filter(|s| s != surface && self.placed.contains(s))
            .collect()
    }

    /// Whether `surface` is snapped or maximised: placed, with a size to return to.
    fn placed_by_layout(&self, surface: &WlSurface) -> bool {
        self.laid_out_snapped.contains_key(surface) || self.laid_out_maximised.contains(surface)
    }

    /// Opens the window menu on `surface`'s window, under its maximise control, with the pointer
    /// there (`entered`, after a rest) or elsewhere (Super Z).
    pub fn open_menu(&mut self, surface: &WlSurface, entered: bool) {
        let Some(window) = self.window_for(surface) else { return };
        let Some(loc) = self.space.element_location(&window) else { return };
        if !self.frames.contains_key(surface) || self.moving.is_some() {
            return;
        }
        // A menu open on another window goes, and its linger with it, so that it cannot close this one.
        self.close_menu();
        let behind = self.behind(surface);
        let names = behind.iter().map(|s| self.apps.name(&app_id(s), &title(s))).collect();
        let bar = frame::bar_rect(Rectangle::new(loc, window.geometry().size));
        let (cx, cy) = Control::Maximise.origin();
        let look = window_menu::Look {
            restore: self.placed_by_layout(surface),
            behind: behind.len(),
            hover: None,
            hint: window_menu::IDLE_HINT.into(),
            glass: self.glass.is_some(),
        };
        self.menu = Some(WindowMenu {
            window: surface.clone(),
            name: self.apps.name(&app_id(surface), &title(surface)),
            behind,
            names,
            control: bar.loc + Point::from((cx, cy)),
            entered,
            look,
            rect: Rectangle::default(),
            buffer: MemoryRenderBuffer::default(),
            choices: Vec::new(),
            previews: Vec::new(),
            shadow: None,
        });
        self.draw_menu();
    }

    /// Draws the window menu for its look: the picture, where it hangs (26 px left of the control
    /// and 6 px under it, kept 8 px inside the screen), its choices, its shadow and its previews.
    fn draw_menu(&mut self) {
        let previews = self.menu_previews();
        let screen = self.screen.mode.size;
        let Some(m) = self.menu.as_mut() else { return };
        let drawn = window_menu::draw(&m.look, &mut self.fonts);
        let (w, h) = (drawn.picture.width, drawn.picture.height);
        let x = (m.control.x - 26).clamp(8, (screen.w - w - 8).max(8));
        let y = (m.control.y + bar::CONTROL + 6).min((screen.h - h - 8).max(8));
        m.rect = Rectangle::new((x, y).into(), (w, h).into());
        m.buffer = text::buffer(&drawn.picture);
        m.choices = drawn
            .choices
            .into_iter()
            .map(|(choice, [cx, cy, cw, ch])| (choice, Rectangle::new((x + cx, y + cy).into(), (cw, ch).into())))
            .collect();
        shape::shadow(&mut m.shadow, &self.shaders, m.rect, window_menu::RADIUS as i32, elevation::MENU);
        m.previews = previews;
        self.request_redraw();
    }

    /// Where the window menu's choice under the pointer puts each window: its own window in accent,
    /// the windows behind it dashed and named, each outlined 4 px inside where it lands.
    fn menu_previews(&mut self) -> Vec<(MemoryRenderBuffer, Rectangle<i32, Logical>)> {
        let Some(m) = self.menu.as_ref() else { return Vec::new() };
        let Some(choice) = m.look.hover else { return Vec::new() };
        let mut zones: Vec<(Rectangle<i32, Logical>, bool, String)> = Vec::new();
        match choice {
            Choice::Place(target) => zones.push((self.target_rect(target), true, m.name.clone())),
            Choice::Arrange(arrangement) => {
                for (i, target) in arrangement.targets().iter().enumerate() {
                    let name = if i == 0 { Some(m.name.clone()) } else { m.names.get(i - 1).cloned() };
                    if let Some(name) = name {
                        zones.push((self.target_rect(*target), i == 0, name));
                    }
                }
            }
            Choice::Restore => {
                if let Some(r) = self.restore_to.get(&m.window) {
                    let framed = Rectangle::new((r.loc.x, r.loc.y - BAR).into(), (r.size.w, r.size.h + BAR).into());
                    zones.push((framed, true, m.name.clone()));
                }
            }
            Choice::Centre | Choice::Display => {}
        }
        zones
            .into_iter()
            .map(|(rect, main, name)| {
                let inset = Rectangle::new(rect.loc + Point::from((4, 4)), (rect.size.w - 8, rect.size.h - 8).into());
                let picture = window_menu::preview(inset.size.w, inset.size.h, main, Some(&name), &mut self.fonts);
                (text::buffer(&picture), inset)
            })
            .collect()
    }

    /// Lights `hover` in the window menu, names it in the foot, and outlines where it puts windows.
    fn set_menu_hover(&mut self, hover: Option<Choice>) {
        let Some(m) = self.menu.as_mut() else { return };
        m.look.hover = hover;
        m.look.hint = hover.map_or(window_menu::IDLE_HINT.to_string(), |c| c.hint(&m.names));
        self.draw_menu();
    }

    /// A press ends a rest on a maximise control: the click acts, and the menu does not open.
    pub fn stop_resting(&mut self) {
        if let Some((_, token)) = self.menu_rest.take() {
            self.handle.remove(token);
        }
    }

    /// Whether a window is being dragged or resized: the window keys wait until it is let go.
    pub fn holding_window(&self) -> bool {
        self.moving.is_some() || self.resizing.values().any(|r| r.held)
    }

    /// Whether the window menu is open.
    pub fn menu_open(&self) -> bool {
        self.menu.is_some()
    }

    /// Closes the window menu, if it is open.
    pub fn close_menu(&mut self) {
        if let Some(token) = self.menu_linger.take() {
            self.handle.remove(token);
        }
        if self.menu.take().is_some() {
            self.request_redraw();
        }
    }

    /// The window menu's choice under `pos`.
    pub fn menu_choice_under(&self, pos: Point<f64, Logical>) -> Option<Choice> {
        match self.hit(pos)? {
            Hit::Menu(choice) => choice,
            _ => None,
        }
    }

    /// A choice of the window menu, taken: the menu closes, and its window is placed and keeps the
    /// keyboard. Move to display, dimmed, does nothing and leaves the menu open.
    pub fn menu_choose(&mut self, choice: Choice) {
        if choice == Choice::Display {
            return;
        }
        let Some(m) = self.menu.take() else { return };
        if let Some(token) = self.menu_linger.take() {
            self.handle.remove(token);
        }
        self.request_redraw();
        self.place_window(&m.window, choice);
    }

    /// Does `choice` with `surface`'s window, from the window menu or its keys: the windows right
    /// behind it for an arrangement, which waits until there are enough of them.
    pub fn place_window(&mut self, surface: &WlSurface, choice: Choice) {
        let Some(window) = self.window_for(surface) else { return };
        match choice {
            Choice::Restore if self.placed_by_layout(surface) => self.restore(&window),
            Choice::Restore | Choice::Display => return,
            Choice::Place(target) => self.snap(&window, target),
            Choice::Arrange(arrangement) => {
                let behind = self.behind(surface);
                if behind.len() < arrangement.behind() {
                    return;
                }
                let windows = std::iter::once(surface.clone()).chain(behind);
                for (target, other) in arrangement.targets().iter().zip(windows) {
                    if let Some(w) = self.window_for(&other) {
                        self.snap(&w, *target);
                    }
                }
            }
            Choice::Centre => self.centre(&window),
        }
        self.focus_window(Some(&window), SERIAL_COUNTER.next_serial());
        self.request_redraw();
    }

    /// Puts `window` in the middle of the work area at the size it has, or, when it is snapped or
    /// maximised, at the size it returns to.
    fn centre(&mut self, window: &Window) {
        let Some(surface) = window.toplevel().map(|t| t.wl_surface().clone()) else { return };
        let placed = self.placed_by_layout(&surface);
        let Some(size) = (if placed { self.restore_to.get(&surface).map(|r| r.size) } else { Some(window.geometry().size) }) else {
            return;
        };
        let top = if window.toplevel().is_some_and(frame::wanted) { BAR } else { 0 };
        let area = self.screen_area();
        let at = Point::from((
            area.loc.x + (area.size.w - size.w) / 2,
            area.loc.y + ((area.size.h - size.h - top) / 2).max(0) + top,
        ));
        if placed {
            self.restore_to.insert(surface, Rectangle::new(at, size));
            self.restore(window);
        } else {
            self.space.map_element(window.clone(), at, false);
            self.refresh_hover();
        }
    }

    /// The app of the dock's tile `i`.
    pub fn dock_app(&self, i: usize) -> Option<AppKey> {
        self.dock.apps.get(i).cloned()
    }

    /// The app whose tile's target is under `pos`.
    pub fn dock_app_under(&self, pos: Point<f64, Logical>) -> Option<AppKey> {
        match self.hit(pos)? {
            Hit::Dock(Some(i)) => self.dock_app(i),
            _ => None,
        }
    }

    /// A click on an app's tile: its window in front is raised and given the keyboard, brought back
    /// first if it was minimised.
    pub fn activate_app(&mut self, key: &AppKey) {
        let Some(window) = self.front_window(key) else { return };
        self.unminimise(&window);
        self.focus_window(Some(&window), SERIAL_COUNTER.next_serial());
    }

    /// Takes `window` off the screen: out of the space, its tile kept in the dock to bring it back.
    /// The keyboard goes to the window then on top. A window held by a drag or a resize stays.
    pub fn minimise(&mut self, window: &Window) {
        let Some(toplevel) = window.toplevel() else { return };
        let surface = toplevel.wl_surface().clone();
        let held = self.moving.as_ref() == Some(&surface) || self.resizing.contains_key(&surface);
        let Some(loc) = self.space.element_location(window).filter(|_| self.placed.contains(&surface) && !held) else {
            return;
        };
        self.space.unmap_elem(window);
        if self.menu.as_ref().is_some_and(|m| m.window == surface || m.behind.contains(&surface)) {
            self.close_menu();
        }
        // The space deactivates only the windows it holds: this one is told itself.
        window.set_activated(false);
        if toplevel.is_initial_configure_sent() {
            toplevel.send_pending_configure();
        }
        self.minimised.push((window.clone(), loc));
        self.hover_stale = true;
        // Only the window that held the keyboard hands it on: with none focused, none is.
        let focus = self.seat.get_keyboard().and_then(|k| k.current_focus());
        if focus.as_ref() == Some(&surface) {
            let top = self.top_window();
            self.focus_window(top.as_ref(), SERIAL_COUNTER.next_serial());
        }
        self.request_redraw();
    }

    /// Brings a minimised window back where it was, on top, laid out as its client's state now says:
    /// it may have been maximised or restored while it was away. Nothing for a window not minimised.
    pub fn unminimise(&mut self, window: &Window) {
        let Some(i) = self.minimised.iter().position(|(w, _)| w == window) else { return };
        let (window, loc) = self.minimised.remove(i);
        self.space.map_element(window.clone(), loc, false);
        self.lay_out(&window);
        self.hover_stale = true;
        self.request_redraw();
    }

    /// A placed window's client changed its app_id: the window moves to the new app's tile, which
    /// joins the dock if it is new, and the old app leaves it if that was its last window.
    pub fn window_app_changed(&mut self, surface: &WlSurface) {
        let Some(old) = self.window_apps.get(surface).cloned() else { return };
        let key = AppKey::of(&app_id(surface), surface);
        if key == old {
            return;
        }
        self.window_apps.insert(surface.clone(), key.clone());
        if !self.dock.apps.contains(&key) {
            self.dock.apps.push(key);
        }
        self.forget_app_if_empty(&old);
        self.hover_stale = true;
        self.request_redraw();
    }

    /// Takes an app out of the dock when no window belongs to it any more.
    fn forget_app_if_empty(&mut self, key: &AppKey) {
        if !self.window_apps.values().any(|k| k == key) {
            self.dock.apps.retain(|k| k != key);
            if self.dock_pressed.as_ref() == Some(key) {
                self.dock_pressed = None;
            }
        }
    }

    /// Brings the window of `surface` back if it is minimised, raised and given the keyboard.
    pub fn bring_back(&mut self, surface: &WlSurface) {
        if let Some(window) = self.minimised_window(surface) {
            self.unminimise(&window);
            self.focus_window(Some(&window), SERIAL_COUNTER.next_serial());
        }
    }

    /// The minimised window whose toplevel surface is `surface`.
    pub fn minimised_window(&self, surface: &WlSurface) -> Option<Window> {
        self.minimised.iter().map(|(w, _)| w).find(|w| w.toplevel().is_some_and(|t| t.wl_surface() == surface)).cloned()
    }

    /// The placed window on top of the stack.
    fn top_window(&self) -> Option<Window> {
        self.space.elements().rev().find(|w| w.toplevel().is_some_and(|t| self.placed.contains(t.wl_surface()))).cloned()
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
        let surface = toplevel.wl_surface().clone();
        self.float(window);
        let initial = Rectangle::new(loc, window.geometry().size);
        // A side shared with another window moves that window's side too.
        let link = self.shared_neighbour(window, edges).and_then(|neighbour| {
            let other = neighbour.toplevel()?.wl_surface().clone();
            let at = self.space.element_location(&neighbour)?;
            self.float(&neighbour);
            let opposite = Edges { left: edges.right, right: edges.left, top: edges.bottom, bottom: edges.top };
            let initial = Rectangle::new(at, neighbour.geometry().size);
            self.resizing.insert(other.clone(), Resizing { edges: opposite, initial, held: true, link: None });
            Some(other)
        });
        self.resizing.insert(surface, Resizing { edges, initial, held: true, link });
        self.close_assist();
        self.close_menu();
        self.assist_after = None;
        self.request_redraw();
        true
    }

    /// A snapped window resized floats at its new size: its tiled states go with the first size.
    fn float(&mut self, window: &Window) {
        let Some(toplevel) = window.toplevel() else { return };
        let surface = toplevel.wl_surface().clone();
        if self.laid_out_snapped.remove(&surface).is_some() | self.snaps.remove(&surface).is_some() {
            self.restore_to.remove(&surface);
            toplevel.with_pending_state(|s| set_tiled(&mut s.states, Sides::default()));
        }
    }

    /// The window across `edges` of `window`, when exactly one side is dragged and another window's
    /// opposite side touches it: within 2 px, the frames' 1 px edges included, along more than 40 px.
    fn shared_neighbour(&self, window: &Window, edges: Edges) -> Option<Window> {
        let sides = [edges.left, edges.right, edges.top, edges.bottom].iter().filter(|s| **s).count();
        if sides != 1 {
            return None;
        }
        let me = self.shape_rect(window, Rectangle::new(self.space.element_location(window)?, window.geometry().size));
        let span = |a0: i32, a1: i32, b0: i32, b1: i32| a1.min(b1) - a0.max(b0);
        self.space
            .elements()
            .rev()
            .filter(|w| *w != window && w.toplevel().is_some_and(|t| self.placed.contains(t.wl_surface()) && !frame::maximised(t)))
            .find(|w| {
                let Some(at) = self.space.element_location(w) else { return false };
                let o = self.shape_rect(w, Rectangle::new(at, w.geometry().size));
                let (mx, my, mr, mb) = (me.loc.x, me.loc.y, me.loc.x + me.size.w, me.loc.y + me.size.h);
                let (ox, oy, or, ob) = (o.loc.x, o.loc.y, o.loc.x + o.size.w, o.loc.y + o.size.h);
                let across = span(my, mb, oy, ob) > 40;
                let along = span(mx, mr, ox, or) > 40;
                (edges.right && (ox - mr).abs() <= 2 && across)
                    || (edges.left && (or - mx).abs() <= 2 && across)
                    || (edges.bottom && (oy - mb).abs() <= 2 && along)
                    || (edges.top && (ob - my).abs() <= 2 && along)
            })
            .cloned()
    }

    /// Sets the size the pointer gives a window being resized, `delta` from the press: within the
    /// client's limits and the compositor's floor, and with its bar below the top bar. The size goes
    /// to the client after the batch of input (`after_dispatch`), and the window is laid out when the
    /// client commits it (`lay_out`).
    pub fn resize_to(&mut self, window: &Window, delta: Point<i32, Logical>) {
        let Some(toplevel) = window.toplevel().cloned() else { return };
        let Some(resizing) = self.resizing.get(toplevel.wl_surface()).filter(|r| r.held) else { return };
        let (edges, initial, link) = (resizing.edges, resizing.initial, resizing.link.clone());
        let mine = self.resized(&toplevel, edges, initial, delta);
        // A shared edge: the line between the two moves as far as both windows allow.
        let partner = link.and_then(|surface| {
            let other = self.window_for(&surface)?.toplevel()?.clone();
            let r = self.resizing.get(&surface)?;
            Some((other, r.edges, r.initial))
        });
        let Some((other, other_edges, other_initial)) = partner else {
            self.ask_size(&toplevel, mine);
            return;
        };
        let theirs = self.resized(&other, other_edges, other_initial, delta);
        let shift = |e: Edges, i: Rectangle<i32, Logical>, size: (i32, i32)| {
            if e.left || e.right {
                side_shift(e.left, i.size.w, size.0)
            } else {
                side_shift(e.top, i.size.h, size.1)
            }
        };
        let (a, b) = (shift(edges, initial, mine), shift(other_edges, other_initial, theirs));
        let line = if a.abs() <= b.abs() { a } else { b };
        let along = if edges.left || edges.right { Point::from((line, 0)) } else { Point::from((0, line)) };
        let mine = self.resized(&toplevel, edges, initial, along);
        let theirs = self.resized(&other, other_edges, other_initial, along);
        self.ask_size(&toplevel, mine);
        self.ask_size(&other, theirs);
    }

    /// Asks a window being resized for `size`, with the resizing state.
    fn ask_size(&self, toplevel: &smithay::wayland::shell::xdg::ToplevelSurface, size: (i32, i32)) {
        toplevel.with_pending_state(|s| {
            s.states.set(xdg_toplevel::State::Resizing);
            s.size = Some(size.into());
        });
    }

    /// The size the pointer gives a window resized by `edges` from `initial`, `delta` from the press:
    /// within its client's limits and the compositor's floor, its bar below the top bar.
    fn resized(
        &self,
        toplevel: &smithay::wayland::shell::xdg::ToplevelSurface,
        edges: Edges,
        initial: Rectangle<i32, Logical>,
        delta: Point<i32, Logical>,
    ) -> (i32, i32) {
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
        (w.max(min_w), h.max(min_h))
    }

    /// The button came up: the client is told the drag is over, and the window's geometry is
    /// reported once it shows.
    pub fn resize_released(&mut self, window: &Window) {
        let Some(toplevel) = window.toplevel() else { return };
        let surface = toplevel.wl_surface().clone();
        let mut link = None;
        if let Some(resizing) = self.resizing.get_mut(&surface) {
            resizing.held = false;
            link = resizing.link.take();
        }
        // The window across a shared edge is let go with it.
        if let Some(other) = link.and_then(|s| self.window_for(&s)) {
            self.resize_released(&other);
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
            Control::Minimise => self.minimise(window),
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
        let laid_out = self.laid_out_maximised.contains(&surface) || self.laid_out_snapped.contains_key(&surface);
        if !laid_out && !self.restore_to.contains_key(&surface) {
            if let Some(loc) = self.space.element_location(window) {
                self.restore_to.insert(surface.clone(), Rectangle::new(loc, window.geometry().size));
            }
        }
        self.snaps.remove(&surface);
        self.drag_outs.remove(&surface);
        let area = self.work_area(window);
        toplevel.with_pending_state(|s| {
            set_tiled(&mut s.states, Sides::default());
            s.states.set(xdg_toplevel::State::Maximized);
            s.size = Some(area.size);
        });
        if toplevel.is_initial_configure_sent() {
            toplevel.send_pending_configure();
        }
    }

    /// Asks the client for its size from before it was maximised or snapped. The window moves back
    /// when the client lets the state go (`lay_out`).
    pub fn restore(&mut self, window: &Window) {
        let Some(toplevel) = window.toplevel() else { return };
        self.snaps.remove(toplevel.wl_surface());
        let before = self.restore_to.get(toplevel.wl_surface()).copied();
        toplevel.with_pending_state(|s| {
            s.states.unset(xdg_toplevel::State::Maximized);
            set_tiled(&mut s.states, Sides::default());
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
            // Let go once the client has caught up: a commit of an older configure (the one that
            // took a snapped window's tiled states away at the press) can come after the release,
            // and the sizes asked after it still need the sides kept where they were.
            let caught_up = with_states(&surface, |states| {
                states
                    .data_map
                    .get::<XdgToplevelSurfaceData>()
                    .is_none_or(|data| data.lock().is_ok_and(|d| d.pending_configures().is_empty()))
            });
            let resizing_state = toplevel.current_state().states.contains(xdg_toplevel::State::Resizing);
            if !resizing.held && caught_up && !resizing_state {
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
            self.laid_out_snapped.remove(&surface);
            self.laid_out_maximised.insert(surface);
        } else if let Some(target) = self.snaps.get(&surface).copied().filter(|_| tiled(toplevel)) {
            let to = self.snapped_content(window, target).loc;
            if self.space.element_location(window) != Some(to) {
                self.space.map_element(window.clone(), to, false);
                self.refresh_hover();
            }
            self.laid_out_maximised.remove(&surface);
            if self.assist_after.as_ref() == Some(&surface) && matches!(target, Target::Left | Target::Right) {
                self.assist_after = None;
                self.open_assist(&surface, target);
            }
            self.laid_out_snapped.insert(surface, target);
        } else if !tiled(toplevel)
            && (self.laid_out_maximised.remove(&surface) | self.laid_out_snapped.remove(&surface).is_some())
        {
            if self.assist.as_ref().is_some_and(|a| a.snapped == surface) {
                self.close_assist();
            }
            // Back where it was, once its client has let every state go: a commit still tiled is a
            // frame drawn before it saw the restore. A window that started maximised was never
            // anywhere else, so it is centred, at the size its client chose. One dragged out goes
            // under the pointer.
            let before = self.restore_to.remove(&surface);
            let to = match self.drag_outs.remove(&surface) {
                Some(out) => {
                    let offset = Point::from((out.fraction * f64::from(window.geometry().size.w), out.offset_y));
                    if let Some(drag) = self.drag.as_mut().filter(|d| d.surface == surface) {
                        drag.offset = offset;
                        drag.waiting = false;
                    }
                    (out.pointer - offset).to_i32_round()
                }
                None => before.map(|r| r.loc).unwrap_or_else(|| self.centred(window)),
            };
            self.move_window(window, to);
            self.refresh_hover();
        }
    }

    /// Starts dragging `window` by its bar, the pointer pressed at `at`. A snapped or maximised
    /// window stays until it is dragged out.
    pub fn start_move(&mut self, window: &Window, at: Point<f64, Logical>) -> bool {
        let Some(toplevel) = window.toplevel() else { return false };
        let Some(loc) = self.space.element_location(window) else { return false };
        let surface = toplevel.wl_surface().clone();
        let free = !frame::maximised(toplevel) && !self.laid_out_snapped.contains_key(&surface);
        self.close_assist();
        self.close_menu();
        self.assist_after = None;
        self.drag = Some(Drag { surface: surface.clone(), press: at, offset: at - loc.to_f64(), free, waiting: false });
        self.moving = Some(surface);
        true
    }

    /// The pointer moved to `at` while `window` is dragged by its bar: the window follows it, comes
    /// out of a snap or maximise once dragged 3 px, and the pointer aims at a snap target.
    pub fn drag_moved(&mut self, window: &Window, at: Point<f64, Logical>) {
        let Some(toplevel) = window.toplevel() else { return };
        let surface = toplevel.wl_surface().clone();
        // A window that closed while it was dragged stays closed: the grab outlives it until the
        // button is released.
        if !self.placed.contains(&surface) {
            return;
        }
        let Some(drag) = self.drag.as_mut().filter(|d| d.surface == surface) else { return };
        if !drag.free {
            let moved = at - drag.press;
            if moved.x.abs() < snap::DRAG_OUT && moved.y.abs() < snap::DRAG_OUT {
                return;
            }
            let width = f64::from(window.geometry().size.w.max(1));
            let fraction = (drag.offset.x / width).clamp(0.0, 1.0);
            let out = DragOut { fraction, offset_y: drag.offset.y, pointer: at };
            drag.free = true;
            drag.waiting = true;
            self.drag_outs.insert(surface.clone(), out);
            self.restore(window);
        }
        // Alt drags freely: no snap target, no pull.
        let free = self.seat.get_keyboard().is_some_and(|k| k.modifier_state().alt);
        let area = self.screen_area();
        let area = [area.loc.x, area.loc.y, area.size.w, area.size.h];
        let target = if free { None } else { snap::target_at(self.screen.mode.size.w, topbar::HEIGHT, area, at.x, at.y) };
        let mut guides = Guides::default();
        let Some(drag) = self.drag.as_ref() else { return };
        if drag.waiting {
            if let Some(out) = self.drag_outs.get_mut(&surface) {
                out.pointer = at;
            }
        } else {
            let mut to = (at - drag.offset).to_i32_round();
            if target.is_none() && !free {
                let size = window.geometry().size;
                let rect = self.shape_rect(window, Rectangle::new(to, size));
                let others: Vec<[i32; 4]> = self
                    .space
                    .elements()
                    .filter(|w| *w != window && w.toplevel().is_some_and(|t| self.placed.contains(t.wl_surface()) && !frame::maximised(t)))
                    .filter_map(|w| {
                        let r = self.shape_rect(w, Rectangle::new(self.space.element_location(w)?, w.geometry().size));
                        Some([r.loc.x, r.loc.y, r.size.w, r.size.h])
                    })
                    .collect();
                let pulled = snap::pull([rect.loc.x, rect.loc.y, rect.size.w, rect.size.h], area, &others);
                to += Point::from((pulled.at[0] - rect.loc.x, pulled.at[1] - rect.loc.y));
                guides = Guides { x: pulled.x, y: pulled.y };
            }
            self.move_window(window, to);
        }
        if guides != self.guides {
            self.guides = guides;
            self.request_redraw();
        }
        self.aim(target);
    }

    /// The rectangle a window's shape fills, for its content at `content`: the framed window's, its
    /// bar and edge included, or the content's for a window that draws its own frame.
    fn shape_rect(&self, window: &Window, content: Rectangle<i32, Logical>) -> Rectangle<i32, Logical> {
        if window.toplevel().is_some_and(|t| self.frames.contains_key(t.wl_surface())) {
            frame::outer_rect(content)
        } else {
            content
        }
    }

    /// The button came up on a dragged window: it snaps to the target armed under the pointer, if
    /// one is.
    pub fn drag_released(&mut self) {
        let drag = self.drag.take();
        self.moving = None;
        self.guides = Guides::default();
        let aim = self.aim.take();
        if let Some(timer) = aim.as_ref().and_then(|a| a.timer) {
            self.handle.remove(timer);
        }
        let armed = aim.filter(|a| a.preview.is_some()).map(|a| a.target);
        if let (Some(drag), Some(target)) = (drag, armed) {
            if let Some(window) = self.window_for(&drag.surface) {
                self.snap(&window, target);
                // A half: the other windows are offered for the other half once it shows there.
                if matches!(target, Target::Left | Target::Right) {
                    self.assist_after = Some(drag.surface.clone());
                }
            }
        }
        // The drag's end is reported once a frame shows it, even when nothing else changes.
        self.request_redraw();
    }

    /// Aims at `target`, or at none: a new target arms after the pointer has stayed on it 150 ms.
    fn aim(&mut self, target: Option<Target>) {
        if self.aim.as_ref().map(|a| a.target) == target {
            return;
        }
        if let Some(timer) = self.aim.take().and_then(|a| a.timer) {
            self.handle.remove(timer);
        }
        self.request_redraw();
        let Some(target) = target else { return };
        let timer = Timer::from_duration(Duration::from_millis(snap::ARM_MS));
        let token = self
            .handle
            .insert_source(timer, move |_, _, state| {
                state.arm(target);
                TimeoutAction::Drop
            })
            .map_err(|e| tracing::warn!("snap timer: {e}"))
            .ok();
        self.aim = Some(Aim { target, timer: token, preview: None });
    }

    /// Wakes the frame loop at `due`, when a glass surface's backdrop may be read again, unless a
    /// wake is already set.
    fn read_tints_at(&mut self, due: std::time::Instant) {
        if self.tint_timer.is_some() {
            return;
        }
        let timer = Timer::from_deadline(due);
        self.tint_timer = self
            .handle
            .insert_source(timer, |_, _, state| {
                state.tint_timer = None;
                state.request_redraw();
                TimeoutAction::Drop
            })
            .map_err(|e| tracing::warn!("tint timer: {e}"))
            .ok();
    }

    /// The pointer stayed on `target`: it arms, and its preview shows.
    fn arm(&mut self, target: Target) {
        let rect = self.target_rect(target);
        let Some(aim) = self.aim.as_mut().filter(|a| a.target == target) else { return };
        aim.timer = None;
        aim.preview = Some((text::buffer(&snap::preview(rect.size.w, rect.size.h)), rect));
        self.request_redraw();
    }

    /// Opens the snap assist for the half `target` left free by `snapped`: the other windows in the
    /// space, the front one first. With none, or with a window already snapped to that half or to
    /// one of its quarters, nothing opens.
    fn open_assist(&mut self, snapped: &WlSurface, target: Target) {
        let side = if target == Target::Left { Target::Right } else { Target::Left };
        let quarters = if side == Target::Left {
            [Target::Left, Target::TopLeft, Target::BottomLeft]
        } else {
            [Target::Right, Target::TopRight, Target::BottomRight]
        };
        let filled = self.laid_out_snapped.iter().any(|(surface, t)| {
            surface != snapped
                && quarters.contains(t)
                && self.space.elements().any(|w| w.toplevel().is_some_and(|tl| tl.wl_surface() == surface))
        });
        if filled {
            return;
        }
        let half = self.target_rect(side);
        // The front windows, as many as fit in the half.
        let windows: Vec<Window> = self
            .space
            .elements()
            .rev()
            .filter(|w| w.toplevel().is_some_and(|t| t.wl_surface() != snapped && self.placed.contains(t.wl_surface())))
            .take(assist::most(half.size.h))
            .cloned()
            .collect();
        if windows.is_empty() {
            return;
        }
        let mut items = Vec::with_capacity(windows.len());
        let mut surfaces = Vec::with_capacity(windows.len());
        for window in &windows {
            let Some(surface) = window.toplevel().map(|t| t.wl_surface().clone()) else { continue };
            let name = self.apps.name(&app_id(&surface), &title(&surface));
            let seed = self.window_apps.get(&surface).map(|k| k.colour_seed()).unwrap_or_default();
            items.push(assist::Item { name, colour: dock::colour_for(&seed) });
            surfaces.push(surface);
        }
        let card = assist::card(&items, &mut self.fonts, self.glass.is_some());
        let (w, h) = (card.picture.width, card.picture.height);
        let at = Point::from((half.loc.x + (half.size.w - w) / 2, half.loc.y + (half.size.h - h) / 2));
        let place = |[x, y, w, h]: [i32; 4]| Rectangle::new(at + Point::from((x, y)), (w, h).into());
        let mut dim = Picture::new(1, 1);
        dim.paint(assist::DIM, |_, _| 1.0);
        self.assist = Some(Assist {
            snapped: snapped.clone(),
            side,
            names: items.into_iter().map(|i| i.name).collect(),
            windows: surfaces,
            half,
            dim: text::buffer(&dim),
            card: text::buffer(&card.picture),
            card_rect: Rectangle::new(at, (w, h).into()),
            items: card.items.into_iter().map(place).collect(),
            not_now: place(card.not_now),
        });
        self.request_redraw();
    }

    /// Closes the snap assist, if it is open.
    pub fn close_assist(&mut self) {
        if self.assist.take().is_some() {
            self.request_redraw();
        }
    }

    /// Whether the snap assist is open.
    pub fn assist_open(&self) -> bool {
        self.assist.is_some()
    }

    /// The snap assist's choice whose pill is under `pos`.
    pub fn assist_choice_under(&self, pos: Point<f64, Logical>) -> Option<AssistChoice> {
        match self.hit(pos)? {
            Hit::Assist(choice) => choice,
            _ => None,
        }
    }

    /// A pill of the snap assist was clicked: its window fills the free half and comes forward, or
    /// "Not now" closes the card.
    pub fn assist_choose(&mut self, choice: AssistChoice) {
        let Some(assist) = self.assist.take() else { return };
        self.request_redraw();
        let AssistChoice::Window(surface) = choice else { return };
        if let Some(window) = self.window_for(&surface) {
            self.snap(&window, assist.side);
            self.focus_window(Some(&window), SERIAL_COUNTER.next_serial());
        }
    }

    /// A target's rectangle in the work area: the framed window's, its bar included.
    fn target_rect(&self, target: Target) -> Rectangle<i32, Logical> {
        let area = self.screen_area();
        let [x, y, w, h] = target.rect([area.loc.x, area.loc.y, area.size.w, area.size.h]);
        Rectangle::new((x, y).into(), (w, h).into())
    }

    /// Where a window snapped to `target` has its content: the target's rectangle below its own bar.
    fn snapped_content(&self, window: &Window, target: Target) -> Rectangle<i32, Logical> {
        let rect = self.target_rect(target);
        let top = if window.toplevel().is_some_and(frame::wanted) { BAR } else { 0 };
        Rectangle::new((rect.loc.x, rect.loc.y + top).into(), (rect.size.w, rect.size.h - top).into())
    }

    /// Asks the client to fill `target`, with the `tiled` states of the sides it touches; the top
    /// edge maximises. The window moves there when the client takes the size on (`lay_out`).
    pub fn snap(&mut self, window: &Window, target: Target) {
        let Some(toplevel) = window.toplevel() else { return };
        let surface = toplevel.wl_surface().clone();
        self.drag_outs.remove(&surface);
        if target == Target::Maximise {
            self.maximise(window);
            return;
        }
        let laid_out = self.laid_out_maximised.contains(&surface) || self.laid_out_snapped.contains_key(&surface);
        if !laid_out && !self.restore_to.contains_key(&surface) {
            if let Some(loc) = self.space.element_location(window) {
                self.restore_to.insert(surface.clone(), Rectangle::new(loc, window.geometry().size));
            }
        }
        let content = self.snapped_content(window, target);
        let sides = target.sides();
        toplevel.with_pending_state(|s| {
            s.states.unset(xdg_toplevel::State::Maximized);
            set_tiled(&mut s.states, sides);
            s.size = Some(content.size);
        });
        if toplevel.is_initial_configure_sent() {
            toplevel.send_pending_configure();
        }
        self.snaps.insert(surface, target);
    }

    /// Recomputes which controls the pointer is over, after windows moved under a still pointer.
    fn refresh_hover(&mut self) {
        if let Some(pointer) = self.seat.get_pointer() {
            self.update_hover(pointer.current_location());
        }
    }

    /// A window went away: forgets it, and when it held the keyboard, the window on top takes it.
    /// When it was its app's last, the app leaves the dock.
    pub fn window_closed(&mut self, surface: &WlSurface) {
        let window = self.space.elements().find(|w| w.toplevel().is_some_and(|t| t.wl_surface() == surface)).cloned();
        if let Some(window) = window {
            self.space.unmap_elem(&window);
        }
        self.minimised.retain(|(w, _)| w.toplevel().is_some_and(|t| t.wl_surface() != surface));
        if self.assist.as_ref().is_some_and(|a| a.snapped == *surface || a.windows.contains(surface)) {
            self.close_assist();
        }
        if self.assist_after.as_ref() == Some(surface) {
            self.assist_after = None;
        }
        if self.menu.as_ref().is_some_and(|m| m.window == *surface || m.behind.contains(surface)) {
            self.close_menu();
        }
        if let Some(key) = self.window_apps.remove(surface) {
            self.forget_app_if_empty(&key);
        }
        self.placed.remove(surface);
        self.frames.remove(surface);
        self.restore_to.remove(surface);
        self.laid_out_maximised.remove(surface);
        self.snaps.remove(surface);
        self.laid_out_snapped.remove(surface);
        self.drag_outs.remove(surface);
        self.resizing.remove(surface);
        self.buffer_kinds.remove(surface);
        self.refresh_hover();
        let focus = self.seat.get_keyboard().and_then(|k| k.current_focus());
        if focus.as_ref().is_none_or(|f| f == surface || !f.is_alive()) {
            let top = self.top_window();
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

/// Sets the `tiled` states of `sides`, and unsets the others.
fn set_tiled(states: &mut smithay::wayland::shell::xdg::ToplevelStateSet, sides: Sides) {
    for (state, on) in [
        (xdg_toplevel::State::TiledLeft, sides.left),
        (xdg_toplevel::State::TiledRight, sides.right),
        (xdg_toplevel::State::TiledTop, sides.top),
        (xdg_toplevel::State::TiledBottom, sides.bottom),
    ] {
        if on {
            states.set(state);
        } else {
            states.unset(state);
        }
    }
}

/// Whether the client's committed state is tiled on any side: it took a snap's size on.
fn tiled(toplevel: &smithay::wayland::shell::xdg::ToplevelSurface) -> bool {
    let states = &toplevel.current_state().states;
    [
        xdg_toplevel::State::TiledLeft,
        xdg_toplevel::State::TiledRight,
        xdg_toplevel::State::TiledTop,
        xdg_toplevel::State::TiledBottom,
    ]
    .into_iter()
    .any(|state| states.contains(state))
}

/// A window's popups, drawn where they open from it: never cut, since a menu may reach past it.
fn popup_elements(renderer: &mut GlesRenderer, window: &Window, loc: Point<i32, Logical>) -> Vec<FrameElement> {
    let Some(toplevel) = window.toplevel() else { return Vec::new() };
    let geometry = window.geometry();
    let origin = (loc - geometry.loc).to_physical(1);
    let mut elements = Vec::new();
    for (popup, offset) in PopupManager::popups_for_surface(toplevel.wl_surface()) {
        let at = origin + (geometry.loc + offset - popup.geometry().loc).to_physical(1);
        let popups = render_elements_from_surface_tree(renderer, popup.wl_surface(), at, 1.0, 1.0, Kind::Unspecified);
        elements.extend(popups.into_iter().map(FrameElement::Surface));
    }
    elements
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
