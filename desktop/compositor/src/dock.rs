//! The dock: drawn by eqos-chrome along the bottom of the screen, above every window, with one tile
//! per open app in the order the apps opened, and the label of the tile under the pointer.

use crate::text;
use eqos_chrome::{Text, dock, glass::Tint};
use smithay::{
    backend::renderer::element::memory::MemoryRenderBuffer,
    reexports::wayland_server::{Resource, protocol::wl_surface::WlSurface},
    utils::{Logical, Point, Rectangle, Size},
};

pub use dock::{HEIGHT, LABEL_GAP, LABEL_RADIUS, Look, MARGIN, MATERIAL, RADIUS, TILE, Tile, colour_for, tile_at, tile_x, tile_y};

/// What the dock takes from the bottom of the work area: its margin below, itself, and the margin
/// above it, where a maximised window stops (board 09). Reserved whether or not the dock has tiles,
/// so that no window moves when the first app opens or the last one closes.
pub const RESERVED: i32 = MARGIN + HEIGHT + MARGIN;

/// What a tile stands for: an app, by its app_id, or a window that names no app, by itself.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum AppKey {
    Id(String),
    Window(WlSurface),
}

impl AppKey {
    /// The app a window belongs to.
    pub fn of(app_id: &str, surface: &WlSurface) -> Self {
        if app_id.is_empty() { AppKey::Window(surface.clone()) } else { AppKey::Id(app_id.to_string()) }
    }

    /// What the tile's colour is chosen by: the app_id, or, for a window that names no app, the
    /// window itself, which keeps its colour while it lives whatever its title becomes.
    pub fn colour_seed(&self) -> String {
        match self {
            AppKey::Id(id) => id.clone(),
            AppKey::Window(surface) => format!("window:{}", surface.id().protocol_id()),
        }
    }
}

/// The dock's apps and its pictures, redrawn when what they show changes.
pub struct Dock {
    /// The apps in the dock, in the order they opened.
    pub apps: Vec<AppKey>,
    look: Option<Look>,
    pub buffer: MemoryRenderBuffer,
    /// The label naming the tile under the pointer: the name and the tint it was drawn with, its
    /// picture and its size.
    label: Option<(String, Tint, MemoryRenderBuffer, Size<i32, Logical>)>,
}

impl Dock {
    pub fn new() -> Self {
        Dock { apps: Vec::new(), look: None, buffer: MemoryRenderBuffer::default(), label: None }
    }

    /// Brings the pictures up to `look`, and the label up to `label_tint`.
    pub fn update(&mut self, look: Look, label_tint: Tint, fonts: &mut Text) {
        let hovered = look.hover.and_then(|i| look.tiles.get(i)).map(|t| t.name.clone());
        let label_drawn = |label: &Option<(String, Tint, _, _)>| match (label, &hovered) {
            (Some((n, t, ..)), Some(name)) => n == name && *t == label_tint,
            (None, None) => true,
            _ => false,
        };
        if self.look.as_ref() == Some(&look) && label_drawn(&self.label) {
            return;
        }
        if self.look.as_ref() != Some(&look) {
            self.buffer = text::buffer(&dock::draw(&look, fonts));
        }
        if !label_drawn(&self.label) {
            self.label = hovered.map(|name| {
                let picture = dock::label(&name, fonts, look.glass, label_tint);
                let size = (picture.width, picture.height).into();
                (name, label_tint, text::buffer(&picture), size)
            });
        }
        self.look = Some(look);
    }

    /// The tint the label is drawn with, while it shows.
    pub fn label_tint(&self) -> Option<Tint> {
        self.label.as_ref().map(|(_, tint, ..)| *tint)
    }

    /// What the dock shows now.
    pub fn look(&self) -> Option<&Look> {
        self.look.as_ref()
    }

    /// The label to draw, and where it goes, on a dock at `rect`.
    pub fn label(&self, rect: Rectangle<i32, Logical>) -> Option<(&MemoryRenderBuffer, Rectangle<i32, Logical>)> {
        let (_, _, buffer, size) = self.label.as_ref()?;
        let i = self.look.as_ref()?.hover?;
        let centre = rect.loc.x + tile_x(i) + TILE / 2;
        let bottom = rect.loc.y + tile_y(true) - LABEL_GAP;
        Some((buffer, Rectangle::new((centre - size.w / 2, bottom - size.h).into(), *size)))
    }
}

/// The dock's place on a screen of `screen` with `tiles` tiles: centred, `MARGIN` above the bottom
/// edge. None without tiles: the dock is not drawn.
pub fn rect(screen: Size<i32, Logical>, tiles: usize) -> Option<Rectangle<i32, Logical>> {
    let width = dock::width(tiles);
    (width > 0).then(|| Rectangle::new(((screen.w - width) / 2, screen.h - MARGIN - HEIGHT).into(), (width, HEIGHT).into()))
}
