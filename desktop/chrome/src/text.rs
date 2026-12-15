//! Text, drawn with the fonts under a directory (the system's are under /usr/share/fonts).
//!
//! cosmic-text shapes and lays out a string and rasterises its glyphs; this module paints them into a
//! picture.

use crate::picture::Picture;
use cosmic_text::{Attrs, Buffer, Color, Family, FeatureTag, FontFeatures, FontSystem, Metrics, Shaping, SwashCache, fontdb};

pub use cosmic_text::Weight;

/// Room around the text for ink past the advances and the line: an overhanging glyph, a descender.
pub const PAD: i32 = 2;

/// What a string cut short ends with.
const ELLIPSIS: &str = "…";

/// A string drawn once, and what it was drawn with.
pub struct Rendered {
    /// The text, PAD pixels in from every edge.
    pub picture: Picture,
    /// The family the font system chose for the string, or `mixed` when it took more than one, or
    /// `none` when it drew nothing.
    pub family: String,
}

pub struct Text {
    fonts: FontSystem,
    glyphs: SwashCache,
}

/// How a string is drawn.
#[derive(Clone, Copy)]
pub struct Style<'a> {
    pub family: &'a str,
    pub weight: Weight,
    /// The font size, in pixels.
    pub size: f32,
    pub rgb: [u8; 3],
    /// Every digit as wide as the others (OpenType `tnum`), so a changing number does not jitter.
    pub tabular: bool,
}

impl Text {
    /// Loads every font under `dir`.
    pub fn new(dir: &str) -> Self {
        let mut db = fontdb::Database::new();
        db.load_fonts_dir(dir);
        tracing::info!("fonts: {} faces under {dir}", db.len());
        Text { fonts: FontSystem::new_with_locale_and_db("en-US".into(), db), glyphs: SwashCache::new() }
    }

    /// True when no font was found: nothing will be drawn.
    pub fn is_empty(&self) -> bool {
        self.fonts.db().is_empty()
    }

    /// `text` in `style`, on a transparent background. With `max_width`, a string wider than it is cut
    /// and ends with an ellipsis; when not even the ellipsis fits, nothing is drawn.
    pub fn render(&mut self, text: &str, style: Style, max_width: Option<f32>) -> Rendered {
        let line_height = (style.size * 1.25).ceil();
        let empty = |family: &str| Rendered {
            picture: Picture::new(1 + 2 * PAD, line_height as i32 + 2 * PAD),
            family: family.into(),
        };
        // cosmic-text panics when it has no font at all to shape with. Without fonts there is no
        // text, and the caller says so.
        if self.is_empty() {
            return empty("none");
        }
        let fitted = match max_width {
            Some(max) => match fit(text, max, |candidate| self.layout(candidate, style).1) {
                Some(fitted) => fitted,
                None => return empty("none"),
            },
            None => text.to_string(),
        };
        let (buffer, width) = self.layout(&fitted, style);

        let mut families = Vec::new();
        for run in buffer.layout_runs() {
            for glyph in run.glyphs {
                let name = self
                    .fonts
                    .db()
                    .face(glyph.font_id)
                    .and_then(|face| face.families.first().map(|(n, _)| n.clone()));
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

        let mut picture = Picture::new(width.ceil() as i32 + 2 * PAD, line_height as i32 + 2 * PAD);
        let (w, h) = (picture.width, picture.height);
        let [r, g, b] = style.rgb;
        buffer.draw(&mut self.fonts, &mut self.glyphs, Color::rgb(r, g, b), |x, y, cw, ch, c| {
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
                        let d = picture.pixels[i + k] as u32;
                        picture.pixels[i + k] = (s + (d * (255 - a) + 127) / 255).min(255) as u8;
                    }
                }
            }
        });
        Rendered { picture, family }
    }

    /// `text` shaped and laid out on one line, and its width.
    fn layout(&mut self, text: &str, style: Style) -> (Buffer, f32) {
        let mut buffer = Buffer::new(&mut self.fonts, Metrics::new(style.size, (style.size * 1.25).ceil()));
        buffer.set_size(&mut self.fonts, None, None);
        let mut attrs = Attrs::new().family(Family::Name(style.family)).weight(style.weight);
        if style.tabular {
            let mut features = FontFeatures::new();
            features.enable(FeatureTag::new(b"tnum"));
            attrs = attrs.font_features(features);
        }
        buffer.set_text(&mut self.fonts, text, &attrs, Shaping::Advanced, None);
        buffer.shape_until_scroll(&mut self.fonts, false);
        let width = buffer.layout_runs().map(|run| run.line_w).fold(0.0, f32::max);
        (buffer, width)
    }
}

/// `text` as it fits in `max`: whole when it fits, else the longest start of it that fits with an
/// ellipsis after it, without trailing spaces. None when not even the ellipsis fits.
pub fn fit(text: &str, max: f32, mut width: impl FnMut(&str) -> f32) -> Option<String> {
    if width(text) <= max {
        return Some(text.to_string());
    }
    // Every place the string can be cut: after each character.
    let cuts: Vec<usize> = text.char_indices().map(|(i, _)| i).skip(1).collect();
    let candidate = |cut: usize| format!("{}{ELLIPSIS}", text[..cut].trim_end());
    // The longest start that fits, by bisection: the width grows with the start.
    let (mut lo, mut hi) = (0usize, cuts.len());
    while lo < hi {
        let mid = (lo + hi).div_ceil(2);
        if width(&candidate(cuts[mid - 1])) <= max {
            lo = mid;
        } else {
            hi = mid - 1;
        }
    }
    if lo > 0 {
        Some(candidate(cuts[lo - 1]))
    } else if width(ELLIPSIS) <= max {
        Some(ELLIPSIS.to_string())
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every character 7 px wide.
    fn mono(s: &str) -> f32 {
        s.chars().count() as f32 * 7.0
    }

    #[test]
    fn a_string_that_fits_is_kept_whole() {
        assert_eq!(fit("eQuanticOS", 70.0, mono).as_deref(), Some("eQuanticOS"));
    }

    #[test]
    fn a_long_string_is_cut_with_an_ellipsis() {
        // 70 px hold ten characters: nine and the ellipsis.
        assert_eq!(fit("eQuanticOS probe", 70.0, mono).as_deref(), Some("eQuanticO…"));
        // The cut never leaves a space before the ellipsis.
        assert_eq!(fit("eqos — forge build", 56.0, mono).as_deref(), Some("eqos —…"));
    }

    #[test]
    fn a_cut_keeps_whole_characters() {
        assert_eq!(fit("ação", 14.0, mono).as_deref(), Some("a…"));
    }

    #[test]
    fn too_little_room_draws_nothing() {
        assert_eq!(fit("eQuanticOS", 7.0, mono).as_deref(), Some("…"));
        assert_eq!(fit("eQuanticOS", 6.0, mono), None);
    }
}
