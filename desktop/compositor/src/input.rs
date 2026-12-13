//! Input from libinput: the pointer moves and clicks, keys go to the
//! focused window.

use crate::state::State;
use smithay::{
    backend::input::{
        AbsolutePositionEvent, Axis, AxisSource, ButtonState, Event, InputBackend, InputEvent, KeyboardKeyEvent,
        PointerAxisEvent, PointerButtonEvent, PointerMotionEvent,
    },
    input::{
        keyboard::FilterResult,
        pointer::{AxisFrame, ButtonEvent, MotionEvent, RelativeMotionEvent},
    },
    reexports::wayland_server::protocol::wl_surface::WlSurface,
    utils::{Logical, Point, SERIAL_COUNTER},
};

impl State {
    pub fn process_input_event<I: InputBackend>(&mut self, event: InputEvent<I>) {
        match event {
            InputEvent::Keyboard { event } => {
                let serial = SERIAL_COUNTER.next_serial();
                let time = Event::time_msec(&event);
                if let Some(keyboard) = self.seat.get_keyboard() {
                    keyboard.input::<(), _>(self, event.key_code(), event.state(), serial, time, |_, _, _| {
                        FilterResult::Forward
                    });
                }
            }
            InputEvent::PointerMotion { event } => {
                let Some(pointer) = self.seat.get_pointer() else { return };
                let location = self.clamp(pointer.current_location() + event.delta());
                self.move_pointer(location, event.time_msec());
                let under = self.surface_under(location);
                pointer.relative_motion(
                    self,
                    under,
                    &RelativeMotionEvent {
                        delta: event.delta(),
                        delta_unaccel: event.delta_unaccel(),
                        utime: event.time(),
                    },
                );
                pointer.frame(self);
            }
            InputEvent::PointerMotionAbsolute { event } => {
                let size = self.screen.mode.size.to_logical(1);
                let location = self.clamp(event.position_transformed(size));
                self.move_pointer(location, event.time_msec());
                if let Some(pointer) = self.seat.get_pointer() {
                    pointer.frame(self);
                }
            }
            InputEvent::PointerButton { event } => {
                let Some(pointer) = self.seat.get_pointer() else { return };
                let serial = SERIAL_COUNTER.next_serial();
                let state = event.state();
                if state == ButtonState::Pressed && !pointer.is_grabbed() {
                    self.focus_at(pointer.current_location(), serial);
                }
                pointer.button(
                    self,
                    &ButtonEvent {
                        button: event.button_code(),
                        state,
                        serial,
                        time: event.time_msec(),
                    },
                );
                pointer.frame(self);
            }
            InputEvent::PointerAxis { event } => {
                let source = event.source();
                let mut frame = AxisFrame::new(event.time_msec()).source(source);
                for axis in [Axis::Horizontal, Axis::Vertical] {
                    let amount = event
                        .amount(axis)
                        .unwrap_or_else(|| event.amount_v120(axis).unwrap_or(0.0) * 15.0 / 120.0);
                    if amount != 0.0 {
                        frame = frame.value(axis, amount);
                        if let Some(v120) = event.amount_v120(axis) {
                            frame = frame.v120(axis, v120 as i32);
                        }
                    }
                    if source == AxisSource::Finger && event.amount(axis) == Some(0.0) {
                        frame = frame.stop(axis);
                    }
                }
                if let Some(pointer) = self.seat.get_pointer() {
                    pointer.axis(self, frame);
                    pointer.frame(self);
                }
            }
            _ => {}
        }
    }

    fn clamp(&self, p: Point<f64, Logical>) -> Point<f64, Logical> {
        let size = self.screen.mode.size;
        (p.x.clamp(0.0, (size.w - 1) as f64), p.y.clamp(0.0, (size.h - 1) as f64)).into()
    }

    fn move_pointer(&mut self, location: Point<f64, Logical>, time: u32) {
        let Some(pointer) = self.seat.get_pointer() else { return };
        let under = self.surface_under(location);
        pointer.motion(
            self,
            under,
            &MotionEvent {
                location,
                serial: SERIAL_COUNTER.next_serial(),
                time,
            },
        );
        self.pointer_moved = true;
        self.request_redraw();
    }

    /// A press raises the window under the pointer and gives it the keyboard;
    /// a press on the desktop takes the keyboard from every window.
    fn focus_at(&mut self, location: Point<f64, Logical>, serial: smithay::utils::Serial) {
        let Some(keyboard) = self.seat.get_keyboard() else { return };
        let window = self.space.element_under(location).map(|(w, _)| w.clone());
        match window {
            Some(window) => {
                self.space.raise_element(&window, true);
                let surface = window.toplevel().map(|t| t.wl_surface().clone());
                keyboard.set_focus(self, surface, serial);
            }
            None => keyboard.set_focus(self, Option::<WlSurface>::None, serial),
        }
        for window in self.space.elements() {
            if let Some(toplevel) = window.toplevel() {
                toplevel.send_pending_configure();
            }
        }
        self.request_redraw();
    }
}
