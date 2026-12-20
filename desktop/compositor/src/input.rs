//! Input from libinput: the pointer moves, clicks and drags windows by their bars, keys go to the
//! focused window.

use crate::{
    grabs::{AssistPress, DockPress, MenuPress, Move, Press, Resize},
    state::{Hit, State},
};
use eqos_chrome::{
    menu::{Arrangement, Choice},
    snap::Target,
};
use smithay::{
    backend::input::{
        AbsolutePositionEvent, Axis, AxisSource, ButtonState, Event, InputBackend, InputEvent, KeyboardKeyEvent,
        PointerAxisEvent, PointerButtonEvent, PointerMotionEvent,
    },
    input::{
        keyboard::{FilterResult, Keysym},
        pointer::{AxisFrame, ButtonEvent, Focus, GrabStartData, MotionEvent, PointerHandle, RelativeMotionEvent},
    },
    utils::{Logical, Point, SERIAL_COUNTER, Serial},
};

/// The left button's evdev code.
const BTN_LEFT: u32 = 0x110;

impl State {
    pub fn process_input_event<I: InputBackend>(&mut self, event: InputEvent<I>) {
        match event {
            InputEvent::Keyboard { event } => {
                let serial = SERIAL_COUNTER.next_serial();
                let time = Event::time_msec(&event);
                let pressed = event.state() == smithay::backend::input::KeyState::Pressed;
                if let Some(keyboard) = self.seat.get_keyboard() {
                    // Escape closes the snap assist or the window menu, and the window menu's keys
                    // act on the active window; the focused window never sees those presses (nor,
                    // Smithay keeps track, their releases).
                    keyboard.input::<(), _>(self, event.key_code(), event.state(), serial, time, |state, mods, key| {
                        let sym = key.modified_sym();
                        if pressed && sym == Keysym::Escape && (state.assist_open() || state.menu_open()) {
                            state.close_assist();
                            state.close_menu();
                            return FilterResult::Intercept(());
                        }
                        match window_key(sym, mods.logo, mods.alt).filter(|_| pressed) {
                            Some(key) => {
                                state.window_key(key);
                                FilterResult::Intercept(())
                            }
                            None => FilterResult::Forward,
                        }
                    });
                    // A test waits for the compositor to have seen a modifier before it drags with
                    // it: the keyboard and the pointer are two devices, read in turn.
                    let m = keyboard.modifier_state();
                    let now = [m.alt, m.ctrl, m.shift, m.logo];
                    if now != self.modifiers {
                        self.modifiers = now;
                        let at = |down: bool| if down { "down" } else { "up" };
                        crate::marks::mark(&format!(
                            "EQUANTICOS_MODIFIERS alt={} ctrl={} shift={} logo={}",
                            at(m.alt),
                            at(m.ctrl),
                            at(m.shift),
                            at(m.logo)
                        ));
                    }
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
                let button = event.button_code();
                let time = event.time_msec();
                if state == ButtonState::Pressed && !pointer.is_grabbed() {
                    self.press(&pointer, button, time, serial);
                }
                pointer.button(self, &ButtonEvent { button, state, serial, time });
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
        self.update_hover(location);
        self.request_redraw();
    }

    /// A press raises the window under the pointer and gives it the keyboard, and a press on the
    /// desktop takes the keyboard from every window. On a bar, it presses a control, starts a drag,
    /// or, the second of a double-click, maximises or restores the window. On the dock, it presses a
    /// tile.
    fn press(&mut self, pointer: &PointerHandle<State>, button: u32, time: u32, serial: Serial) {
        let location = pointer.current_location();
        let hit = self.hit(location);
        // The snap assist closes on a press anywhere but its card, which then goes where it would;
        // so does the window menu, and a press on its window's maximise control still maximises.
        if self.assist_open() && !matches!(hit, Some(Hit::Assist(_))) {
            self.close_assist();
        }
        if self.menu_open() && !matches!(hit, Some(Hit::Menu(_))) {
            self.close_menu();
        }
        self.stop_resting();
        match hit {
            Some(Hit::Client(window, ..)) => self.focus_window(Some(&window), serial),
            // The top bar keeps the keyboard where it is: its menus act on the active app.
            Some(Hit::TopBar) => {}
            // So does the dock, until a tile acts on release (DockPress). It answers the left button.
            Some(Hit::Dock(tile)) => {
                let Some(key) = tile.and_then(|i| self.dock_app(i)).filter(|_| button == BTN_LEFT) else { return };
                self.dock_pressed = Some(key.clone());
                self.request_redraw();
                let start = GrabStartData { focus: None, button, location };
                pointer.set_grab(self, DockPress { start, key }, serial, Focus::Clear);
            }
            // The window menu keeps the keyboard where it is; a choice acts on release over it.
            Some(Hit::Menu(choice)) => {
                let Some(choice) = choice.filter(|_| button == BTN_LEFT) else { return };
                let start = GrabStartData { focus: None, button, location };
                pointer.set_grab(self, MenuPress { start, choice }, serial, Focus::Clear);
            }
            // The snap assist's card keeps the keyboard where it is; a pill acts on release over it.
            Some(Hit::Assist(choice)) => {
                let Some(choice) = choice.filter(|_| button == BTN_LEFT) else { return };
                let start = GrabStartData { focus: None, button, location };
                pointer.set_grab(self, AssistPress { start, choice }, serial, Focus::Clear);
            }
            None => self.focus_window(None, serial),
            // A grip resizes the window it frames, raised and given the keyboard first.
            Some(Hit::Grip(window, edges)) => {
                self.focus_window(Some(&window), serial);
                if button == BTN_LEFT && self.start_resize(&window, edges) {
                    let start = GrabStartData { focus: None, button, location };
                    pointer.set_grab(self, Resize { start, window }, serial, Focus::Clear);
                }
            }
            Some(Hit::Bar(window, control)) => {
                self.focus_window(Some(&window), serial);
                // The bar answers the left button only; the others raise and focus the window.
                if button != BTN_LEFT {
                    return;
                }
                let Some(surface) = window.toplevel().map(|t| t.wl_surface().clone()) else { return };
                let start = GrabStartData { focus: None, button, location };
                match control {
                    Some(control) => {
                        self.pressed = Some((surface, control));
                        pointer.set_grab(self, Press { start, window, control }, serial, Focus::Clear);
                    }
                    None if self.double_click(&window, time, location) => self.toggle_maximise(&window),
                    // A drag, which brings a snapped or maximised window back out once it moves.
                    None => {
                        if self.start_move(&window, location) {
                            pointer.set_grab(self, Move { start, window }, serial, Focus::Clear);
                        }
                    }
                }
            }
        }
    }
}

/// What a key held with Super does to the active window: board 20's keys.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WindowKey {
    /// Opens the window menu (Super Z).
    Menu,
    Choose(Choice),
}

/// The window key for `sym` with Super (`logo`) and Alt held as they are; none without Super.
fn window_key(sym: Keysym, logo: bool, alt: bool) -> Option<WindowKey> {
    if !logo {
        return None;
    }
    let choose = |c| Some(WindowKey::Choose(c));
    match (sym, alt) {
        (Keysym::Left, false) => choose(Choice::Place(Target::Left)),
        (Keysym::Right, false) => choose(Choice::Place(Target::Right)),
        (Keysym::Up, true) => choose(Choice::Place(Target::Top)),
        (Keysym::Down, true) => choose(Choice::Place(Target::Bottom)),
        (Keysym::Up, false) => choose(Choice::Arrange(Arrangement::Fill)),
        (Keysym::Down, false) => choose(Choice::Restore),
        (Keysym::_2, true) => choose(Choice::Arrange(Arrangement::Two)),
        (Keysym::_3, true) => choose(Choice::Arrange(Arrangement::Three)),
        (Keysym::_4, true) => choose(Choice::Arrange(Arrangement::Four)),
        (Keysym::c | Keysym::C, false) => choose(Choice::Centre),
        (Keysym::z | Keysym::Z, false) => Some(WindowKey::Menu),
        _ => None,
    }
}

impl State {
    /// Acts on a window key, on the window with the keyboard.
    fn window_key(&mut self, key: WindowKey) {
        // A window being dragged or resized is the grab's until it is let go.
        if self.holding_window() {
            return;
        }
        let Some(surface) = self.seat.get_keyboard().and_then(|k| k.current_focus()) else { return };
        match key {
            WindowKey::Menu => self.open_menu(&surface, false),
            WindowKey::Choose(choice) => {
                self.close_menu();
                self.place_window(&surface, choice);
            }
        }
    }
}
