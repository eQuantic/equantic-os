//! The frame the compositor draws around a window that asks for one: the titlebar above the content,
//! a 1 px edge down the sides and along the bottom, corners rounded to the bar's radius, and the
//! shadow the window casts. A maximised window meets the screen: square corners, and no shadow.
//!
//! A window's geometry stays its content's. The frame is drawn around it, and hit around it.

use crate::{
    shape::{self, Painted, Shaders},
    text,
};
use eqos_chrome::{Text, bar, elevation::Elevation};
use smithay::{
    backend::renderer::element::memory::MemoryRenderBuffer,
    reexports::wayland_protocols::xdg::{
        decoration::zv1::server::zxdg_toplevel_decoration_v1::Mode as DecorationMode, shell::server::xdg_toplevel,
    },
    utils::{Logical, Point, Rectangle},
    wayland::shell::xdg::ToplevelSurface,
};

pub use bar::{Control, EDGE, HEIGHT as BAR};

/// Whether the client has taken server-side decorations on: the mode it acked and committed, so a
/// window is never framed on a configure it has not seen.
pub fn wanted(toplevel: &ToplevelSurface) -> bool {
    toplevel.current_state().decoration_mode == Some(DecorationMode::ServerSide)
}

/// Whether the client's committed state is maximised.
pub fn maximised(toplevel: &ToplevelSurface) -> bool {
    toplevel.current_state().states.contains(xdg_toplevel::State::Maximized)
}

/// Where a framed window's bar is, for its content at `content`.
pub fn bar_rect(content: Rectangle<i32, Logical>) -> Rectangle<i32, Logical> {
    Rectangle::new(
        (content.loc.x - EDGE, content.loc.y - BAR).into(),
        (content.size.w + 2 * EDGE, BAR).into(),
    )
}

/// The rectangle a framed window's shape fills, for its content at `content`: the bar above, the
/// edge on each side and below.
pub fn outer_rect(content: Rectangle<i32, Logical>) -> Rectangle<i32, Logical> {
    Rectangle::new(
        (content.loc.x - EDGE, content.loc.y - BAR).into(),
        (content.size.w + 2 * EDGE, content.size.h + BAR + EDGE).into(),
    )
}

/// The radius of a framed window's corners, outside its edge: none when it is maximised.
pub fn radius(maximised: bool) -> i32 {
    if maximised { 0 } else { bar::RADIUS }
}

/// Whether `pos` is on a framed, unmaximised window's shape, for its content at `content`: in its
/// rectangle and not in a corner cut away.
pub fn on_shape(content: Rectangle<i32, Logical>, pos: Point<f64, Logical>) -> bool {
    let outer = outer_rect(content).to_f64();
    let r = f64::from(bar::RADIUS).min(outer.size.w / 2.0).min(outer.size.h / 2.0);
    if !outer.contains(pos) {
        return false;
    }
    // Within a corner's square, the point must be within the corner's circle.
    let (left, right) = (outer.loc.x + r, outer.loc.x + outer.size.w - r);
    let (top, bottom) = (outer.loc.y + r, outer.loc.y + outer.size.h - r);
    let dx = if pos.x < left { left - pos.x } else if pos.x > right { pos.x - right } else { 0.0 };
    let dy = if pos.y < top { top - pos.y } else if pos.y > bottom { pos.y - bottom } else { 0.0 };
    dx * dx + dy * dy <= r * r
}

/// Where a window's content is cut to, for its content at `content`, and the cut's radius: the
/// content's rectangle with the corners of the shape inside the edge, concentric with the outside.
/// It starts the radius above the content, under the bar, so that only its bottom corners cut.
pub fn clip(content: Rectangle<i32, Logical>) -> (Rectangle<i32, Logical>, i32) {
    // No more than half the content's width: a narrower window is round at the bottom, not faded.
    let r = (bar::RADIUS - EDGE).min(content.size.w / 2);
    let clip = Rectangle::new((content.loc.x, content.loc.y - r).into(), (content.size.w, content.size.h + r).into());
    (clip, r)
}

/// The pictures and shapes of one window's frame, redrawn when what they show changes.
pub struct Frame {
    look: Option<bar::Look>,
    pub bar: MemoryRenderBuffer,
    /// Down the sides and along the bottom.
    pub edge: Option<Painted>,
    /// None while the window is maximised.
    pub shadow: Option<Painted>,
}

impl Frame {
    pub fn new() -> Self {
        Frame { look: None, bar: MemoryRenderBuffer::default(), edge: None, shadow: None }
    }

    /// Brings the frame up to `look`, around content at `content`.
    pub fn update(&mut self, look: bar::Look, content: Rectangle<i32, Logical>, fonts: &mut Text, shaders: &Shaders) {
        let outer = outer_rect(content);
        let radius = radius(look.maximised);
        let colour = bar::edge(look.active).premultiplied();
        shape::edge(&mut self.edge, shaders, outer, BAR, radius, EDGE, colour);
        if look.maximised {
            self.shadow = None;
        } else {
            shape::shadow(&mut self.shadow, shaders, outer, radius, Elevation::of(look.active));
        }
        if self.look.as_ref() != Some(&look) {
            self.bar = text::buffer(&bar::draw(&look, fonts));
            self.look = Some(look);
        }
    }
}
