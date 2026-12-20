//! The eQuantic symbol, read from the design canvas's own SVGs (`logo-white-symbol.svg` for dark
//! backgrounds and `logo-symbol.svg` for light ones, copied into `assets/` because the desktop is
//! built from `desktop/` alone), and drawn at any size.

use crate::path::{self, Path};
use crate::picture::{Colour, Picture};

/// The symbol, white and lime, for dark backgrounds.
const SVG: &str = include_str!("../assets/eqos-symbol.svg");
/// The symbol in colour, brand blue and green, for light ones.
const COLOUR_SVG: &str = include_str!("../assets/eqos-symbol-colour.svg");

/// The symbol's paths and their colours, and the size of the square they are drawn in.
pub struct Symbol {
    layers: Vec<(Path, Colour)>,
    view: f32,
}

impl Symbol {
    /// Reads the symbol. It is part of the program, so a symbol it cannot read is a defect of the
    /// build, and the tests catch it first.
    pub fn new() -> Self {
        Self::read(SVG).expect("the eQuantic symbol's SVG reads")
    }

    /// The symbol in colour, for a light background.
    pub fn colour() -> Self {
        Self::read(COLOUR_SVG).expect("the eQuantic colour symbol's SVG reads")
    }

    fn read(svg: &str) -> Result<Self, String> {
        let view = attribute(svg, "viewBox")
            .and_then(|v| v.split_whitespace().nth(2).map(str::to_string))
            .and_then(|w| w.parse::<f32>().ok())
            .ok_or("no square viewBox")?;
        let mut layers = Vec::new();
        for element in svg.split("<path").skip(1) {
            let element = &element[..element.find('>').ok_or("an unclosed path")?];
            let data = attribute(element, "d").ok_or("a path without data")?;
            let fill = attribute(element, "fill").ok_or("a path without a fill")?;
            layers.push((path::parse(&data)?, colour(&fill)?));
        }
        if layers.is_empty() {
            return Err("no path".into());
        }
        Ok(Symbol { layers, view })
    }

    /// Draws the symbol `size` pixels square with its top-left corner at (x, y).
    pub fn draw(&self, picture: &mut Picture, x: f32, y: f32, size: f32) {
        let scale = size / self.view;
        for (path, colour) in &self.layers {
            path::fill(picture, path, scale, (x, y), *colour);
        }
    }
}

impl Default for Symbol {
    fn default() -> Self {
        Self::new()
    }
}

/// The value of `name="..."` in `text`.
fn attribute(text: &str, name: &str) -> Option<String> {
    let start = text.find(&format!(" {name}=\""))? + name.len() + 3;
    let end = text[start..].find('"')? + start;
    Some(text[start..end].to_string())
}

/// A fill: `white` or `#RRGGBB`.
fn colour(fill: &str) -> Result<Colour, String> {
    if fill == "white" {
        return Ok(Colour::rgb(255, 255, 255));
    }
    let hex = fill.strip_prefix('#').filter(|h| h.len() == 6).ok_or(format!("fill {fill} is not read"))?;
    let byte = |i: usize| u8::from_str_radix(&hex[i..i + 2], 16).map_err(|_| format!("fill {fill} is not read"));
    Ok(Colour::rgb(byte(0)?, byte(2)?, byte(4)?))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_copy_is_the_design_canvas_symbol() {
        // The canvas's file, from the repository, at test time only: the desktop recipe builds
        // `desktop/` alone, which is why the copy exists.
        let canvas = include_str!("../../../design/canvas/assets/logo-white-symbol.svg");
        assert_eq!(SVG, canvas, "desktop/chrome/assets/eqos-symbol.svg drifted from the design canvas");
        let canvas = include_str!("../../../design/canvas/assets/logo-symbol.svg");
        assert_eq!(COLOUR_SVG, canvas, "desktop/chrome/assets/eqos-symbol-colour.svg drifted from the design canvas");
    }

    #[test]
    fn the_colour_symbol_reads_brand_blue_and_green() {
        let symbol = Symbol::colour();
        assert_eq!(symbol.layers.len(), 2);
        assert_eq!(symbol.layers[0].1, Colour::rgb(0x00, 0x50, 0xa0));
        assert_eq!(symbol.layers[1].1, Colour::rgb(0x80, 0xb8, 0x5c));
    }

    #[test]
    fn the_symbol_reads_white_and_lime() {
        let symbol = Symbol::new();
        assert_eq!(symbol.layers.len(), 2);
        assert_eq!(symbol.layers[0].1, Colour::rgb(255, 255, 255));
        assert_eq!(symbol.layers[1].1, Colour::rgb(0xac, 0xf2, 0x7f));
        assert_eq!(symbol.view, 1024.0);
    }

    #[test]
    fn the_symbol_fills_at_22_px() {
        let mut picture = Picture::new(22, 22);
        Symbol::new().draw(&mut picture, 0.0, 0.0, 22.0);
        let inked = (0..22).flat_map(|y| (0..22).map(move |x| (x, y))).filter(|&(x, y)| picture.pixel(x, y)[3] > 0).count();
        // The glyph is about 13 px across, centred: ink in the middle, none in the corners.
        assert!(inked > 60 && inked < 300, "{inked} pixels inked");
        assert_eq!(picture.pixel(0, 0)[3], 0);
        assert_eq!(picture.pixel(21, 21)[3], 0);
        assert!(picture.pixel(11, 3)[3] > 0 || picture.pixel(11, 4)[3] > 0, "the ring's top");
    }

    #[test]
    fn a_fill_it_does_not_read_is_refused() {
        assert!(colour("red").is_err());
        assert!(Symbol::read("<svg viewBox=\"0 0 10 10\"><path d=\"M0 0 Q1 1 2 2\" fill=\"white\"/></svg>").is_err());
    }
}
