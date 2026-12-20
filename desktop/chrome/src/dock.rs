//! The dock, as the design canvas draws it (board 07): a bar 72 px tall with corners of 24, holding
//! one 52 px tile per app, 10 px in from its ends and 10 px apart, with a 4 px dot under the tile of
//! a running app. The tile under the pointer rises 6 px, and its name shows above it in a label.
//!
//! The dock and its label are Thin glass: the compositor blurs and saturates what is behind them,
//! and their pictures hold the fill, the 1 px edge, the rim and the tiles, or the solid fallback
//! without the blur. Their tint follows what is behind them: the fill, the running dots' ink and
//! the label's.
//!
//! No app ships an icon yet, so a tile is the first letter of the app's name on one of the board's
//! own tile colours, chosen by the app's id so that it keeps it.

use crate::picture::{self, Colour, Picture};
use crate::text::{self, Style, Text, Weight};
use crate::glass::{self, Surface, Tint};

/// The dock's height.
pub const HEIGHT: i32 = 72;
/// Between the dock and the bottom of the screen; and between the dock and the work area above it,
/// where a maximised window stops (board 09).
pub const MARGIN: i32 = 14;
/// The dock's corners: the tiles' radius and the inset, so that they share a centre.
pub const RADIUS: f32 = 24.0;
/// A tile, and its corners.
pub const TILE: i32 = 52;
const TILE_RADIUS: f32 = 14.0;
/// From the dock's ends to the first and last tiles, and between tiles.
pub const INSET: i32 = 10;
pub const GAP: i32 = 10;
/// How far the tile under the pointer rises.
pub const LIFT: i32 = 6;
/// The running dot: its size, and how far its bottom is below the tile's.
const DOT: f32 = 4.0;
const DOT_BELOW: f32 = 8.0;
/// The dot's ink at 80 %.
const DOT_OPACITY: f32 = 0.8;
/// The dock's glass, and its label's.
pub const MATERIAL: glass::Material = glass::THIN;
/// A pressed tile compresses, and darkens.
const PRESSED_SCALE: f32 = 0.92;
const PRESSED_DIM: f32 = 0.85;
/// The letter on a tile: white, as the board's icons are drawn.
const LETTER_SIZE: f32 = 22.0;
const LETTER_RGB: [u8; 3] = [0xff; 3];

/// The label above the tile under the pointer: 16 px above the tile, 12 px text in thin glass with
/// corners of 10, padded 4 and 10.
pub const LABEL_GAP: i32 = 16;
pub const LABEL_RADIUS: f32 = 10.0;
const LABEL_PAD: (i32, i32) = (10, 4);
const LABEL_SIZE: f32 = 12.0;
/// The longest a label's text is drawn: a longer name, such as the title of a window that names no
/// app, is cut with an ellipsis.
pub const LABEL_MAX: f32 = 320.0;

/// The colours of the board's own tiles (Acervo, the browser, Settings) and the brand's blue, each
/// under white ink at 3 : 1 or more, which the letter, large and bold, needs.
pub const TILE_COLOURS: [Colour; 4] = [
    Colour::rgb(0x1f, 0x6f, 0xd1),
    Colour::rgb(0x12, 0xa5, 0x94),
    Colour::rgb(0x5d, 0x66, 0x80),
    Colour::rgb(0x00, 0x50, 0xa0),
];

/// An app in the dock.
#[derive(Clone, Debug, PartialEq)]
pub struct Tile {
    /// The app's name: its letter is drawn, and the label shows it.
    pub name: String,
    pub colour: Colour,
    /// The app has a window open.
    pub running: bool,
}

/// What the dock shows. Two docks that look the same are the same picture.
#[derive(Clone, Debug, PartialEq)]
pub struct Look {
    pub tiles: Vec<Tile>,
    /// The tile under the pointer, raised.
    pub hover: Option<usize>,
    /// The tile the button is down on, compressed.
    pub pressed: Option<usize>,
    /// Glass, or the solid fallback.
    pub glass: bool,
    /// The fill and the ink, for what is behind the dock now.
    pub tint: Tint,
}

/// The dock's width with `tiles` tiles; none without.
pub fn width(tiles: usize) -> i32 {
    match tiles {
        0 => 0,
        n => 2 * INSET + n as i32 * TILE + (n as i32 - 1) * GAP,
    }
}

/// Where tile `i` starts across the dock.
pub fn tile_x(i: usize) -> i32 {
    INSET + i as i32 * (TILE + GAP)
}

/// Where a tile's top is on the dock, raised or not.
pub fn tile_y(raised: bool) -> i32 {
    (HEIGHT - TILE) / 2 - if raised { LIFT } else { 0 }
}

/// The tile whose target is at (x, y) on a dock of `tiles` tiles. A tile's target is the dock's full
/// height across the tile and half of each gap beside it, out to the dock's ends for the first and
/// last: the pointer never falls between two tiles.
pub fn tile_at(tiles: usize, x: i32, y: i32) -> Option<usize> {
    if tiles == 0 || !(0..HEIGHT).contains(&y) || !(0..width(tiles)).contains(&x) {
        return None;
    }
    let i = ((x - INSET + GAP / 2).max(0) / (TILE + GAP)) as usize;
    Some(i.min(tiles - 1))
}

/// The tile colour for an app, from its id: one of `TILE_COLOURS`, the same on every boot (FNV-1a).
pub fn colour_for(id: &str) -> Colour {
    let hash = id.bytes().fold(0x811c_9dc5u32, |h, b| (h ^ u32::from(b)).wrapping_mul(0x0100_0193));
    TILE_COLOURS[hash as usize % TILE_COLOURS.len()]
}

/// The letter a tile shows: the name's first, as a capital.
pub fn letter(name: &str) -> String {
    name.trim().chars().next().map(|c| c.to_uppercase().collect()).unwrap_or_default()
}

/// The dock, drawn: nothing when it has no tiles.
pub fn draw(look: &Look, fonts: &mut Text) -> Picture {
    let w = width(look.tiles.len());
    let mut dock = Picture::new(w, HEIGHT);
    if look.tiles.is_empty() {
        return dock;
    }
    let Tint { ink: marks, fill } = look.tint;
    glass::paint(&mut dock, &Surface { material: MATERIAL, fill: Some(fill), radius: RADIUS, edge: true, glass: look.glass, ink: marks });
    let [r, g, b] = marks.rgb();
    let dot_colour = Colour::rgba(r, g, b, DOT_OPACITY);

    for (i, tile) in look.tiles.iter().enumerate() {
        let raised = look.hover == Some(i) || look.pressed == Some(i);
        let (x, y) = (tile_x(i) as f32, tile_y(raised) as f32);
        let size = TILE as f32;
        let (centre_x, centre_y) = (x + size / 2.0, y + size / 2.0);
        let pressed = look.pressed == Some(i);
        let (half, radius, colour) = if pressed {
            (size * PRESSED_SCALE / 2.0, TILE_RADIUS * PRESSED_SCALE, tile.colour.dimmed(PRESSED_DIM))
        } else {
            (size / 2.0, TILE_RADIUS, tile.colour)
        };
        let square = picture::rounded_rect(centre_x - half, centre_y - half, centre_x + half, centre_y + half, [radius; 4]);
        dock.paint(colour, &square);

        let letter = letter(&tile.name);
        if !letter.is_empty() {
            let style = Style { family: "Inter", weight: Weight::SEMIBOLD, size: LETTER_SIZE, rgb: LETTER_RGB, tabular: false };
            let glyph = fonts.render(&letter, style, None).picture;
            // Centred by its ink, not its line: a capital sits above the line's descender room.
            if let Some((x0, y0, x1, y1)) = ink(&glyph) {
                let gx = (centre_x - (x0 + x1) as f32 / 2.0).round() as i32;
                let gy = (centre_y - (y0 + y1) as f32 / 2.0).round() as i32;
                dock.draw(&glyph, gx, gy, 1.0);
            }
        }

        if tile.running {
            let bottom = y + size + DOT_BELOW;
            let dot = picture::rounded_rect(centre_x - DOT / 2.0, bottom - DOT, centre_x + DOT / 2.0, bottom, [DOT / 2.0; 4]);
            dock.paint(dot_colour, dot);
        }
    }
    dock
}

/// The label that names the tile under the pointer: its text in thin glass, or solid without the
/// blur, like the dock, cut with an ellipsis past `LABEL_MAX`, in the ink of its `tint`.
pub fn label(name: &str, fonts: &mut Text, glass: bool, tint: Tint) -> Picture {
    let Tint { ink, fill } = tint;
    let style = Style { family: "Inter", weight: Weight::NORMAL, size: LABEL_SIZE, rgb: ink.rgb(), tabular: false };
    let text = fonts.render(name, style, Some(LABEL_MAX)).picture;
    let (ink_w, line) = (text.width - 2 * text::PAD, text.height - 2 * text::PAD);
    let (w, h) = (ink_w + 2 * LABEL_PAD.0 + 2, line + 2 * LABEL_PAD.1 + 2);
    let mut label = Picture::new(w, h);
    glass::paint(&mut label, &Surface { material: MATERIAL, fill: Some(fill), radius: LABEL_RADIUS, edge: true, glass, ink });
    label.draw(&text, 1 + LABEL_PAD.0 - text::PAD, 1 + LABEL_PAD.1 - text::PAD, 1.0);
    label
}

/// The box a picture's ink covers, its far edges exclusive; none when it is blank.
fn ink(picture: &Picture) -> Option<(i32, i32, i32, i32)> {
    let mut found: Option<(i32, i32, i32, i32)> = None;
    for y in 0..picture.height {
        for x in 0..picture.width {
            if picture.pixel(x, y)[3] > 0 {
                let (x0, y0, x1, y1) = found.unwrap_or((x, y, x + 1, y + 1));
                found = Some((x0.min(x), y0.min(y), x1.max(x + 1), y1.max(y + 1)));
            }
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    fn no_text() -> Text {
        Text::new("/nonexistent")
    }

    fn tiles(n: usize) -> Vec<Tile> {
        (0..n).map(|i| Tile { name: format!("App {i}"), colour: TILE_COLOURS[i % 4], running: true }).collect()
    }

    fn look(n: usize) -> Look {
        // The solid fallback, whose colours the tests read as they are.
        Look { tiles: tiles(n), hover: None, pressed: None, glass: false, tint: MATERIAL.resting() }
    }

    /// A pixel as straight RGB, from the picture's premultiplied BGRA.
    fn rgb(picture: &Picture, x: i32, y: i32) -> [u8; 3] {
        let [b, g, r, a] = picture.pixel(x, y);
        let straight = |v: u8| if a == 0 { 0 } else { ((u32::from(v) * 255 + u32::from(a) / 2) / u32::from(a)) as u8 };
        [straight(r), straight(g), straight(b)]
    }

    #[test]
    fn the_dock_is_as_wide_as_the_board_lays_its_tiles() {
        assert_eq!(width(0), 0);
        assert_eq!(width(1), 72);
        assert_eq!(width(3), 196);
        assert_eq!([tile_x(0), tile_x(1), tile_x(2)], [10, 72, 134]);
        assert_eq!((tile_y(false), tile_y(true)), (10, 4));
    }

    #[test]
    fn every_point_of_the_dock_belongs_to_a_tile() {
        assert_eq!(tile_at(3, 0, 36), Some(0));
        assert_eq!(tile_at(3, 66, 36), Some(0), "the first half of the gap");
        assert_eq!(tile_at(3, 67, 36), Some(1), "the second half");
        assert_eq!(tile_at(3, 195, 0), Some(2));
        assert_eq!(tile_at(3, 196, 36), None, "past the end");
        assert_eq!(tile_at(3, 100, 72), None, "below");
        assert_eq!(tile_at(0, 0, 0), None);
    }

    #[test]
    fn the_dock_is_solid_with_its_edge_and_rounded_corners() {
        let dock = draw(&look(2), &mut no_text());
        assert_eq!(dock.pixel(0, 0)[3], 0, "outside the corner");
        assert_eq!(rgb(&dock, 66, 36), [0x23, 0x28, 0x38], "between the tiles");
        // The edge: 18 % white over the background.
        let mix = |v: u8| (f32::from(v) * 0.82 + 255.0 * 0.18).round() as u8;
        assert_eq!(rgb(&dock, 66, 0), [mix(0x23), mix(0x28), mix(0x38)]);
    }

    #[test]
    fn on_glass_the_dock_lets_what_is_behind_show_between_its_tiles() {
        let dock = draw(&Look { glass: true, ..look(2) }, &mut no_text());
        // White at 8 %, premultiplied: the compositor's blur shows through the rest.
        assert_eq!(dock.pixel(66, 36), [20, 20, 20, 20], "between the tiles");
        assert!(dock.pixel(66, 1)[3] > dock.pixel(66, 36)[3], "the rim's highlight inside the edge");
        let label = label("", &mut no_text(), true, MATERIAL.resting());
        assert_eq!(label.pixel(label.width / 2, label.height / 2)[3], 20);
    }

    #[test]
    fn a_tile_has_its_colour_and_a_dot_under_it() {
        let dock = draw(&look(2), &mut no_text());
        assert_eq!(rgb(&dock, 20, 30), [0x1f, 0x6f, 0xd1]);
        assert_eq!(rgb(&dock, 82, 30), [0x12, 0xa5, 0x94]);
        assert_eq!(rgb(&dock, 11, 11), [0x23, 0x28, 0x38], "the tile's corner is rounded");
        // The dot's bottom is 8 px under the tile's, which is at 62: rows 66 to 69, at its centre.
        let background = [0x23, 0x28, 0x38];
        assert_ne!(rgb(&dock, 36, 67), background);
        assert_eq!(rgb(&dock, 36, 64), background);
        assert_eq!(rgb(&dock, 36, 71), [0x23u8, 0x28, 0x38].map(|v| (f32::from(v) * 0.82 + 255.0 * 0.18).round() as u8));
        let idle = Look { tiles: vec![Tile { running: false, ..tiles(1)[0].clone() }], ..look(1) };
        assert_eq!(rgb(&draw(&idle, &mut no_text()), 36, 67), background, "no dot when not running");
    }

    #[test]
    fn the_tile_under_the_pointer_rises() {
        let rest = draw(&look(2), &mut no_text());
        let raised = draw(&Look { hover: Some(1), ..look(2) }, &mut no_text());
        let background = [0x23, 0x28, 0x38];
        // Low in it at rest is the background once it has risen (above its dot, which rose with it),
        // and its top rises into the inset.
        assert_eq!(rgb(&rest, 98, 58), [0x12, 0xa5, 0x94]);
        assert_eq!(rgb(&raised, 98, 58), background);
        assert_ne!(rgb(&raised, 98, 61), background, "the dot, 6 px higher");
        assert_eq!(rgb(&rest, 98, 6), background);
        assert_eq!(rgb(&raised, 98, 6), [0x12, 0xa5, 0x94]);
        // The other tile stays.
        assert_eq!(rgb(&raised, 36, 60), [0x1f, 0x6f, 0xd1]);
    }

    #[test]
    fn a_pressed_tile_compresses_and_darkens() {
        let pressed = draw(&Look { hover: Some(0), pressed: Some(0), ..look(1) }, &mut no_text());
        // 52 px at 0.92 is 47.84: two pixels in from each side of the raised tile is the background.
        assert_eq!(rgb(&pressed, 11, 30), [0x23, 0x28, 0x38]);
        assert_eq!(rgb(&pressed, 36, 30), channels(Colour::rgb(0x1f, 0x6f, 0xd1).dimmed(PRESSED_DIM)));
    }

    #[test]
    fn a_tile_keeps_its_colour_and_shows_its_name_s_letter() {
        assert_eq!(colour_for("eqos-probe-gl"), colour_for("eqos-probe-gl"));
        assert!(TILE_COLOURS.contains(&colour_for("")));
        let spread: std::collections::HashSet<_> =
            (0..32).map(|i| format!("app-{i}")).map(|id| TILE_COLOURS.iter().position(|c| *c == colour_for(&id))).collect();
        assert_eq!(spread.len(), TILE_COLOURS.len(), "every colour is used");
        assert_eq!(letter("GL Probe"), "G");
        assert_eq!(letter("  acervo"), "A");
        assert_eq!(letter("ébano"), "É");
        assert_eq!(letter(""), "");
    }

    #[test]
    fn the_label_is_solid_and_padded() {
        let label = label("", &mut no_text(), false, MATERIAL.resting());
        // No font: the text is the empty picture's line, padded 4 and 10, inside the edge.
        assert_eq!(label.width, 1 + 2 * LABEL_PAD.0 + 2);
        assert_eq!(rgb(&label, label.width / 2, label.height / 2), [0x23, 0x28, 0x38]);
        assert_eq!(label.pixel(0, 0)[3], 0, "its corners are rounded");
    }

    fn channels(c: Colour) -> [u8; 3] {
        [c.r, c.g, c.b]
    }
}
