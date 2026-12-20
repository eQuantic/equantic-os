//! eqos-compositor: the eQuanticOS Wayland compositor.
//!
//! It owns the display through KMS, the input devices through libinput and
//! the seat through libseat, and shows Wayland clients' windows, drawn with
//! OpenGL ES through Mesa's EGL and GBM.

mod apps;
mod cursor;
mod dock;
mod frame;
mod glass;
mod grabs;
mod handlers;
mod input;
mod marks;
mod screen;
mod shape;
mod state;
mod text;
mod topbar;

use smithay::{
    backend::{
        libinput::{LibinputInputBackend, LibinputSessionInterface},
        session::{Event as SessionEvent, Session, libseat::LibSeatSession},
    },
    reexports::{calloop::EventLoop, input::Libinput, wayland_server::Display},
};
use state::State;
use std::error::Error;

/// The Wayland socket's name, in $XDG_RUNTIME_DIR. Fixed, so the session's
/// clients know it without being told.
const SOCKET_NAME: &str = "wayland-0";

fn main() -> Result<(), Box<dyn Error>> {
    tracing_subscriber::fmt()
        .with_writer(std::io::stderr)
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("warn")),
        )
        .init();

    let mut event_loop: EventLoop<State> = EventLoop::try_new()?;
    let display: Display<State> = Display::new()?;

    // The seat: libseat hands out the display and input devices, and takes
    // them back when another session becomes active.
    let (session, session_events) = LibSeatSession::new().map_err(|e| format!("libseat: {e}"))?;

    let screen = screen::Screen::open(session.clone(), &event_loop.handle(), &display.handle())?;
    let mut state = State::new(&mut event_loop, display, screen, SOCKET_NAME)?;

    let mut libinput = Libinput::new_with_udev::<LibinputSessionInterface<LibSeatSession>>(session.clone().into());
    libinput
        .udev_assign_seat(&session.seat())
        .map_err(|()| "libinput could not take the seat's devices")?;
    let input_events = LibinputInputBackend::new(libinput.clone());
    event_loop
        .handle()
        .insert_source(input_events, |event, _, state| state.process_input_event(event))?;

    event_loop.handle().insert_source(session_events, move |event, _, state| match event {
        SessionEvent::PauseSession => {
            libinput.suspend();
            state.screen.pause();
        }
        SessionEvent::ActivateSession => {
            if libinput.resume().is_err() {
                tracing::error!("libinput did not resume");
            }
            state.screen.resume();
            state.request_redraw();
        }
    })?;

    state.request_redraw();
    event_loop.run(None, &mut state, |state| state.after_dispatch())?;
    Ok(())
}
