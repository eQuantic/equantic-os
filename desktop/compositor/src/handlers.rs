//! The Wayland protocols the compositor speaks: wl_compositor, wl_shm,
//! xdg-shell and xdg-decoration, wl_seat, wl_data_device and wl_output.

use crate::{
    frame,
    grabs::{Move, Resize},
    state::{ClientState, State},
};
use eqos_chrome::grip::Edges;
use smithay::{
    backend::{
        allocator::dmabuf::Dmabuf,
        renderer::{ImportDma, utils::on_commit_buffer_handler},
    },
    delegate_compositor, delegate_data_device, delegate_dmabuf, delegate_output, delegate_seat, delegate_shm,
    delegate_xdg_decoration, delegate_xdg_shell,
    desktop::{PopupKind, Window},
    input::{
        Seat, SeatHandler, SeatState,
        pointer::{CursorImageStatus, Focus},
    },
    reexports::{
        wayland_protocols::xdg::{
            decoration::zv1::server::zxdg_toplevel_decoration_v1::Mode as DecorationMode,
            shell::server::xdg_toplevel,
        },
        wayland_server::{
            Client, Resource,
            protocol::{wl_buffer, wl_seat, wl_surface::WlSurface},
        },
    },
    utils::Serial,
    wayland::{
        buffer::BufferHandler,
        compositor::{
            BufferAssignment, CompositorClientState, CompositorHandler, CompositorState, SurfaceAttributes, get_parent,
            is_sync_subsurface, with_states,
        },
        dmabuf::{DmabufGlobal, DmabufHandler, DmabufState, ImportNotifier, get_dmabuf},
        output::OutputHandler,
        selection::{
            SelectionHandler,
            data_device::{ClientDndGrabHandler, DataDeviceHandler, DataDeviceState, ServerDndGrabHandler, set_data_device_focus},
        },
        shell::xdg::{
            PopupSurface, PositionerState, ToplevelSurface, XdgShellHandler, XdgShellState, XdgToplevelSurfaceData,
            decoration::XdgDecorationHandler,
        },
        shm::{ShmHandler, ShmState},
    },
};

impl CompositorHandler for State {
    fn compositor_state(&mut self) -> &mut CompositorState {
        &mut self.compositor_state
    }

    fn client_compositor_state<'a>(&self, client: &'a Client) -> &'a CompositorClientState {
        &client.get_data::<ClientState>().expect("every client gets ClientState").compositor_state
    }

    fn commit(&mut self, surface: &WlSurface) {
        // Note what kind of buffer arrived, before the renderer takes it.
        let kind = with_states(surface, |states| {
            match &states.cached_state.get::<SurfaceAttributes>().current().buffer {
                Some(BufferAssignment::NewBuffer(buffer)) if get_dmabuf(buffer).is_ok() => Some("dmabuf"),
                Some(BufferAssignment::NewBuffer(_)) => Some("shm"),
                _ => None,
            }
        });
        if let Some(kind) = kind {
            self.buffer_kinds.insert(surface.clone(), kind);
        }
        on_commit_buffer_handler::<Self>(surface);
        if !is_sync_subsurface(surface) {
            let mut root = surface.clone();
            while let Some(parent) = get_parent(&root) {
                root = parent;
            }
            // A minimised window keeps committing: it is kept up to date, and laid out when it
            // comes back.
            let minimised = self.minimised_window(&root);
            let window = self
                .space
                .elements()
                .find(|w| w.toplevel().is_some_and(|t| t.wl_surface() == &root))
                .cloned()
                .or_else(|| minimised.clone());
            if let Some(window) = window {
                window.on_commit();
                if &root == surface {
                    let configured = with_states(surface, |states| {
                        states
                            .data_map
                            .get::<XdgToplevelSurfaceData>()
                            .is_some_and(|d| d.lock().is_ok_and(|d| d.initial_configure_sent))
                    });
                    if !configured {
                        if let Some(toplevel) = window.toplevel() {
                            toplevel.send_configure();
                        }
                    }
                }
                if minimised.is_none() {
                    self.place_if_new(&window);
                    self.lay_out(&window);
                }
            }
        }
        self.popups.commit(surface);
        if let Some(PopupKind::Xdg(popup)) = self.popups.find_popup(surface) {
            if !popup.is_initial_configure_sent() {
                let _ = popup.send_configure();
            }
        }
        self.request_redraw();
    }
}

impl BufferHandler for State {
    fn buffer_destroyed(&mut self, _buffer: &wl_buffer::WlBuffer) {}
}

impl ShmHandler for State {
    fn shm_state(&self) -> &ShmState {
        &self.shm_state
    }
}

impl XdgShellHandler for State {
    fn xdg_shell_state(&mut self) -> &mut XdgShellState {
        &mut self.xdg_shell_state
    }

    fn new_toplevel(&mut self, surface: ToplevelSurface) {
        // Mapped now, placed on its first commit with a size.
        let window = Window::new_wayland_window(surface);
        self.space.map_element(window, (0, 0), false);
    }

    fn new_popup(&mut self, surface: PopupSurface, _positioner: PositionerState) {
        let _ = self.popups.track_popup(PopupKind::Xdg(surface));
    }

    fn reposition_request(&mut self, surface: PopupSurface, positioner: PositionerState, token: u32) {
        surface.with_pending_state(|state| {
            state.geometry = positioner.get_geometry();
            state.positioner = positioner;
        });
        surface.send_repositioned(token);
    }

    fn grab(&mut self, _surface: PopupSurface, _seat: wl_seat::WlSeat, _serial: Serial) {}

    /// A client that draws its own frame asks to be dragged: honoured when the press it names is the
    /// one the pointer holds, and it was on this window.
    fn move_request(&mut self, surface: ToplevelSurface, seat: wl_seat::WlSeat, serial: Serial) {
        let Some(seat) = Seat::<State>::from_resource(&seat) else { return };
        let Some(pointer) = seat.get_pointer() else { return };
        let Some(start) = pointer.grab_start_data().filter(|_| pointer.has_grab(serial)) else { return };
        // The press must have been on this window: its surface, or one of its subsurfaces.
        let on_this_window = start.focus.as_ref().is_some_and(|(focus, _)| {
            let mut root = focus.clone();
            while let Some(parent) = get_parent(&root) {
                root = parent;
            }
            &root == surface.wl_surface()
        });
        let Some(window) = self.window_for(surface.wl_surface()) else { return };
        if !on_this_window || frame::maximised(&surface) {
            return;
        }
        let Some(origin) = self.space.element_location(&window) else { return };
        self.moving = Some(surface.wl_surface().clone());
        pointer.set_grab(self, Move { start, window, origin }, serial, Focus::Clear);
    }

    /// A client that draws its own frame asks to be resized by a side or a corner: honoured as a move
    /// is, when the press it names is the one the pointer holds and it was on this window.
    fn resize_request(
        &mut self,
        surface: ToplevelSurface,
        seat: wl_seat::WlSeat,
        serial: Serial,
        edges: xdg_toplevel::ResizeEdge,
    ) {
        let Some(seat) = Seat::<State>::from_resource(&seat) else { return };
        let Some(pointer) = seat.get_pointer() else { return };
        let Some(start) = pointer.grab_start_data().filter(|_| pointer.has_grab(serial)) else { return };
        let on_this_window = start.focus.as_ref().is_some_and(|(focus, _)| {
            let mut root = focus.clone();
            while let Some(parent) = get_parent(&root) {
                root = parent;
            }
            &root == surface.wl_surface()
        });
        let Some(window) = self.window_for(surface.wl_surface()) else { return };
        use xdg_toplevel::ResizeEdge as E;
        let edges = match edges {
            E::Top => Edges::TOP,
            E::Bottom => Edges::BOTTOM,
            E::Left => Edges::LEFT,
            E::Right => Edges::RIGHT,
            E::TopLeft => Edges::TOP.and(Edges::LEFT),
            E::TopRight => Edges::TOP.and(Edges::RIGHT),
            E::BottomLeft => Edges::BOTTOM.and(Edges::LEFT),
            E::BottomRight => Edges::BOTTOM.and(Edges::RIGHT),
            _ => return,
        };
        if on_this_window && self.start_resize(&window, edges) {
            pointer.set_grab(self, Resize { start, window }, serial, Focus::Clear);
        }
    }

    /// A minimised window asked to be maximised comes back first: the request is for a window the
    /// user is to see.
    fn maximize_request(&mut self, surface: ToplevelSurface) {
        self.bring_back(surface.wl_surface());
        match self.window_for(surface.wl_surface()) {
            Some(window) => self.maximise(&window),
            // Not placed yet: the state goes out with the first configure, and the window is laid
            // out maximised once it commits.
            None => surface.with_pending_state(|s| {
                s.states.set(xdg_toplevel::State::Maximized);
            }),
        }
    }

    fn unmaximize_request(&mut self, surface: ToplevelSurface) {
        self.bring_back(surface.wl_surface());
        if let Some(window) = self.window_for(surface.wl_surface()) {
            self.restore(&window);
        }
    }

    /// A client asks for its window to be minimised (`xdg_toplevel.set_minimized`): done as the
    /// titlebar's control does it. The protocol tells the client nothing back.
    fn minimize_request(&mut self, surface: ToplevelSurface) {
        if let Some(window) = self.window_for(surface.wl_surface()) {
            self.minimise(&window);
        }
    }

    fn title_changed(&mut self, _surface: ToplevelSurface) {
        self.request_redraw();
    }

    fn app_id_changed(&mut self, surface: ToplevelSurface) {
        self.window_app_changed(surface.wl_surface());
    }

    fn toplevel_destroyed(&mut self, surface: ToplevelSurface) {
        self.window_closed(surface.wl_surface());
    }
}

/// xdg-decoration: the compositor prefers to draw the frame, and honours a client that asks to draw
/// its own. A client that never asks draws its own, as the protocol says.
impl XdgDecorationHandler for State {
    fn new_decoration(&mut self, toplevel: ToplevelSurface) {
        set_decoration(&toplevel, DecorationMode::ServerSide);
    }

    fn request_mode(&mut self, toplevel: ToplevelSurface, mode: DecorationMode) {
        set_decoration(&toplevel, mode);
    }

    fn unset_mode(&mut self, toplevel: ToplevelSurface) {
        set_decoration(&toplevel, DecorationMode::ServerSide);
    }
}

/// Sets the mode the next configure carries, and sends it if the client has had its first one.
fn set_decoration(toplevel: &ToplevelSurface, mode: DecorationMode) {
    toplevel.with_pending_state(|state| state.decoration_mode = Some(mode));
    if toplevel.is_initial_configure_sent() {
        toplevel.send_pending_configure();
    }
}

impl SeatHandler for State {
    type KeyboardFocus = WlSurface;
    type PointerFocus = WlSurface;
    type TouchFocus = WlSurface;

    fn seat_state(&mut self) -> &mut SeatState<State> {
        &mut self.seat_state
    }

    fn cursor_image(&mut self, _seat: &Seat<Self>, _image: CursorImageStatus) {}

    fn focus_changed(&mut self, seat: &Seat<Self>, focused: Option<&WlSurface>) {
        let client = focused.and_then(|s| self.display.get_client(s.id()).ok());
        set_data_device_focus(&self.display, seat, client);
    }
}

impl SelectionHandler for State {
    type SelectionUserData = ();
}

impl DataDeviceHandler for State {
    fn data_device_state(&self) -> &DataDeviceState {
        &self.data_device_state
    }
}

impl DmabufHandler for State {
    fn dmabuf_state(&mut self) -> &mut DmabufState {
        &mut self.dmabuf_state
    }

    fn dmabuf_imported(&mut self, _global: &DmabufGlobal, dmabuf: Dmabuf, notifier: ImportNotifier) {
        // Refused now, not at the first frame: the client learns at once.
        if self.screen.renderer.import_dmabuf(&dmabuf, None).is_ok() {
            let _ = notifier.successful::<State>();
        } else {
            notifier.failed();
        }
    }
}

impl ClientDndGrabHandler for State {}
impl ServerDndGrabHandler for State {}
impl OutputHandler for State {}

delegate_compositor!(State);
delegate_shm!(State);
delegate_xdg_shell!(State);
delegate_xdg_decoration!(State);
delegate_seat!(State);
delegate_data_device!(State);
delegate_dmabuf!(State);
delegate_output!(State);
