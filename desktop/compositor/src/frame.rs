//! The frame the compositor draws around a window that asks for one: the titlebar above the content,
//! and a 1 px edge down the sides and along the bottom.
//!
//! A window's geometry stays its content's. The frame is drawn around it, and hit around it.

use crate::text;
use eqos_chrome::{Text, bar};
use smithay::{
    backend::renderer::element::{memory::MemoryRenderBuffer, solid::SolidColorBuffer},
    reexports::wayland_protocols::xdg::{
        decoration::zv1::server::zxdg_toplevel_decoration_v1::Mode as DecorationMode, shell::server::xdg_toplevel,
    },
    utils::{Logical, Point, Rectangle, Size},
    wayland::shell::xdg::ToplevelSurface,
};

pub use bar::{Control, HEIGHT as BAR, EDGE};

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

/// The pictures of one window's frame, redrawn when what they show changes.
pub struct Frame {
    look: Option<bar::Look>,
    pub bar: MemoryRenderBuffer,
    /// Left, right and bottom.
    pub edges: [SolidColorBuffer; 3],
}

impl Frame {
    pub fn new() -> Self {
        Frame {
            look: None,
            bar: MemoryRenderBuffer::default(),
            edges: std::array::from_fn(|_| SolidColorBuffer::default()),
        }
    }

    /// Brings the frame up to `look`, around content of `size`.
    pub fn update(&mut self, look: bar::Look, size: Size<i32, Logical>, fonts: &mut Text) {
        let colour = bar::edge(look.active).premultiplied();
        let (w, h) = (size.w, size.h);
        self.edges[0].update((EDGE, h + EDGE), colour);
        self.edges[1].update((EDGE, h + EDGE), colour);
        self.edges[2].update((w, EDGE), colour);
        if self.look.as_ref() != Some(&look) {
            self.bar = text::buffer(&bar::draw(&look, fonts));
            self.look = Some(look);
        }
    }

    /// Where each edge goes, for content at `content`: in the order of `edges`.
    pub fn edge_places(content: Rectangle<i32, Logical>) -> [Point<i32, Logical>; 3] {
        let Rectangle { loc, size } = content;
        [
            (loc.x - EDGE, loc.y).into(),
            (loc.x + size.w, loc.y).into(),
            (loc.x, loc.y + size.h).into(),
        ]
    }
}
