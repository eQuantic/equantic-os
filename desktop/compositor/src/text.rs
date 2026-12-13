//! Text, drawn with the fonts the system ships under /usr/share/fonts.
//!
//! cosmic-text shapes and lays out a string and rasterises its glyphs; this module paints them into a
//! memory buffer the renderer draws like any other picture.

use cosmic_text::{
    Attrs, Buffer, Color, Family, FontSystem, Metrics, Shaping, SwashCache, Weight, fontdb,
};
use smithay::{
    backend::{allocator::Fourcc, renderer::element::memory::MemoryRenderBuffer},
    utils::Transform,
};

/// Where the system's fonts are.
const FONTS: &str = "/usr/share/fonts";

/// Room around the text for ink past the advances and the line: an overhanging glyph, a descender.
pub const PAD: i32 = 2;

/// A string drawn once, and what it was drawn with.
pub struct Label {
    pub buffer: MemoryRenderBuffer,
    pub width: i32,
    pub height: i32,
    /// The family the font system chose for the string, or `mixed` when it took more than one.
    pub family: String,
}

pub struct Text {
    fonts: FontSystem,
    glyphs: SwashCache,
}

impl Text {
    pub fn new() -> Self {
        let mut db = fontdb::Database::new();
        db.load_fonts_dir(FONTS);
        tracing::info!("fonts: {} faces under {FONTS}", db.len());
        Text {
            fonts: FontSystem::new_with_locale_and_db("en-US".into(), db),
            glyphs: SwashCache::new(),
        }
    }

    /// `text` in `family` at `size` px, `weight`, in `rgb`, on a transparent background.
    pub fn label(&mut self, text: &str, family: &str, weight: Weight, size: f32, rgb: [u8; 3]) -> Label {
        let line_height = (size * 1.25).ceil();
        // cosmic-text panics when it has no font at all to shape with. A system without fonts still
        // gets its desktop, with nothing drawn where the text would be, and says so.
        if self.fonts.db().is_empty() {
            tracing::warn!("no font under {FONTS}: \"{text}\" is not drawn");
            return Label {
                buffer: MemoryRenderBuffer::from_slice(&[0; 4], Fourcc::Argb8888, (1, 1), 1, Transform::Normal, None),
                width: 1 + 2 * PAD,
                height: line_height as i32 + 2 * PAD,
                family: "none".into(),
            };
        }
        let mut buffer = Buffer::new(&mut self.fonts, Metrics::new(size, line_height));
        buffer.set_size(&mut self.fonts, None, None);
        let attrs = Attrs::new().family(Family::Name(family)).weight(weight);
        buffer.set_text(&mut self.fonts, text, &attrs, Shaping::Advanced, None);
        buffer.shape_until_scroll(&mut self.fonts, false);

        let mut width = 0.0f32;
        let mut families = Vec::new();
        for run in buffer.layout_runs() {
            width = width.max(run.line_w);
            for glyph in run.glyphs {
                let name = self.fonts.db().face(glyph.font_id).and_then(|face| face.families.first().map(|(n, _)| n.clone()));
                if let Some(name) = name.filter(|n| !families.contains(n)) {
                    families.push(name);
                }
            }
        }
        let family = match families.as_slice() {
            [] => "none".to_string(),
            [one] => one.clone(),
            _ => "mixed".to_string(),
        };

        // The text is drawn PAD pixels in from every edge, so ink past the advances is kept.
        let (w, h) = (width.ceil() as i32 + 2 * PAD, line_height as i32 + 2 * PAD);
        // Premultiplied ARGB8888: B, G, R, A in memory, each colour scaled by the coverage.
        let mut pixels = vec![0u8; (w * h * 4) as usize];
        let colour = Color::rgb(rgb[0], rgb[1], rgb[2]);
        buffer.draw(&mut self.fonts, &mut self.glyphs, colour, |x, y, cw, ch, c| {
            let a = c.a() as u32;
            if a == 0 {
                return;
            }
            let premultiply = |v: u8| (v as u32 * a + 127) / 255;
            let src = [premultiply(c.b()), premultiply(c.g()), premultiply(c.r()), a];
            let (x, y) = (x + PAD, y + PAD);
            for yy in y.max(0)..(y + ch as i32).min(h) {
                for xx in x.max(0)..(x + cw as i32).min(w) {
                    let i = ((yy * w + xx) * 4) as usize;
                    // Over what is already there, so where two glyphs' edges meet neither erases the
                    // other.
                    for (k, s) in src.iter().enumerate() {
                        let d = pixels[i + k] as u32;
                        pixels[i + k] = (s + (d * (255 - a) + 127) / 255).min(255) as u8;
                    }
                }
            }
        });

        Label {
            buffer: MemoryRenderBuffer::from_slice(&pixels, Fourcc::Argb8888, (w, h), 1, Transform::Normal, None),
            width: w,
            height: h,
            family,
        }
    }
}
