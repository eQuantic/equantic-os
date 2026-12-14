//! Text on the desktop, drawn by eqos-chrome with the fonts the system ships under /usr/share/fonts,
//! and handed to the renderer as a picture.

use eqos_chrome::{Picture, Text, text::Style};
use smithay::{
    backend::{allocator::Fourcc, renderer::element::memory::MemoryRenderBuffer},
    utils::Transform,
};

pub use eqos_chrome::text::PAD;

/// Where the system's fonts are.
pub const FONTS: &str = "/usr/share/fonts";

/// A string drawn once, and what it was drawn with.
pub struct Label {
    pub buffer: MemoryRenderBuffer,
    pub width: i32,
    pub height: i32,
    /// The family the font system chose for the string, or `mixed` when it took more than one.
    pub family: String,
}

/// A picture, as the renderer takes it.
pub fn buffer(picture: &Picture) -> MemoryRenderBuffer {
    MemoryRenderBuffer::from_slice(
        &picture.pixels,
        Fourcc::Argb8888,
        (picture.width, picture.height),
        1,
        Transform::Normal,
        None,
    )
}

/// `text` in `style`, on a transparent background.
pub fn label(fonts: &mut Text, text: &str, style: Style) -> Label {
    // A system without fonts still gets its desktop, with nothing drawn where the text would be, and
    // says so.
    if fonts.is_empty() {
        tracing::warn!("no font under {FONTS}: \"{text}\" is not drawn");
    }
    let rendered = fonts.render(text, style, None);
    Label {
        buffer: buffer(&rendered.picture),
        width: rendered.picture.width,
        height: rendered.picture.height,
        family: rendered.family,
    }
}
