//! Snap assist, as the design canvas's board 10 draws it: once a window has snapped to a half, the
//! other half dims and a card in it offers the other windows, "Fill the other side", one pill per
//! window with its app's colour and name, and "Not now".
//!
//! The card is glass, as board 10 draws it with the design's glass class: what is behind it blurred
//! 28 and saturated 180 %, as Regular glass is, under the card's own colour at 85 %, inside the
//! glass's 1 px edge and its rim. Without the blur, it is the solid fallback.

use crate::glass::{self, Ink, Surface};
use crate::picture::{self, Colour, Picture};
use crate::text::{self, Style, Text, Weight};

/// What dims the free half under the card.
pub const DIM: Colour = Colour::rgba(11, 16, 32, 0.35);

/// The card: padded 16, rows 10 apart, corners of 16.
const PAD: i32 = 16;
const GAP: i32 = 10;
pub const RADIUS: f32 = 16.0;
/// The card's glass: board 10's class, Regular's blur and rim, with the card's own fill.
pub const MATERIAL: glass::Material = glass::Material {
    fill: Colour::rgba(28, 34, 54, 0.85),
    shade: Some(Colour::rgba(0, 0, 0, 0.18)),
    ..glass::REGULAR
};
/// The title, Inter 13/600.
const TITLE: &str = "Fill the other side";
const TITLE_SIZE: f32 = 13.0;
const INK: [u8; 3] = [0xee, 0xf1, 0xf8];

/// A pill: 30 px tall with corners of 15, padded 12, its swatch 12 px with corners of 4 and 8 px from
/// the name, in Inter 12/500, on white at 10 %. "Not now" has no swatch and no fill, its name dimmer.
pub const PILL: i32 = 30;
const PILL_PAD: i32 = 12;
const SWATCH: i32 = 12;
const SWATCH_RADIUS: f32 = 4.0;
const SWATCH_GAP: i32 = 8;
const PILL_SIZE: f32 = 12.0;
const PILL_FILL: Colour = Colour::rgba(255, 255, 255, 0.10);
/// A name is cut with an ellipsis past this width, as the dock's label is, so the card stays well
/// inside its half.
pub const NAME_MAX: f32 = 320.0;
const NOT_NOW: &str = "Not now";
const NOT_NOW_INK: [u8; 3] = [0xa4, 0xac, 0xc0];

/// A window the card offers: its app's name and colour.
#[derive(Clone, Debug, PartialEq)]
pub struct Item {
    pub name: String,
    pub colour: Colour,
}

/// The card, drawn: its picture, each item's pill and "Not now"'s, as `[x, y, w, h]` on the card.
pub struct Card {
    pub picture: Picture,
    pub items: Vec<[i32; 4]>,
    pub not_now: [i32; 4],
}

/// How many windows a card offers in a half `height` tall: the pills that fit under the title, with
/// "Not now" last.
pub fn most(height: i32) -> usize {
    let title = (TITLE_SIZE * 1.25).ceil() as i32;
    usize::try_from((height - 2 * PAD - title) / (GAP + PILL) - 1).unwrap_or(0)
}

/// The card offering `items`, in that order, on glass or, without the blur, solid.
pub fn card(items: &[Item], fonts: &mut Text, glass: bool) -> Card {
    let title_style = Style { family: "Inter", weight: Weight::SEMIBOLD, size: TITLE_SIZE, rgb: INK, tabular: false };
    let title = fonts.render(TITLE, title_style, None).picture;
    let pill_style = |rgb| Style { family: "Inter", weight: Weight::MEDIUM, size: PILL_SIZE, rgb, tabular: false };
    let names: Vec<Picture> =
        items.iter().map(|i| fonts.render(&i.name, pill_style(INK), Some(NAME_MAX)).picture).collect();
    let not_now_text = fonts.render(NOT_NOW, pill_style(NOT_NOW_INK), None).picture;

    let ink = |p: &Picture| p.width - 2 * text::PAD;
    let line = |p: &Picture| p.height - 2 * text::PAD;
    let item_w = |name: &Picture| PILL_PAD + SWATCH + SWATCH_GAP + ink(name) + PILL_PAD;
    let not_now_w = PILL_PAD + ink(&not_now_text) + PILL_PAD;
    let inner = names.iter().map(item_w).chain([not_now_w, ink(&title)]).max().unwrap_or(0);
    let title_h = line(&title);
    let rows = items.len() as i32 + 1;
    let (w, h) = (2 * PAD + inner, 2 * PAD + title_h + rows * (GAP + PILL));

    let mut card = Picture::new(w, h);
    // Its own fill at 85 % leaves the ink light over any backdrop.
    glass::paint(&mut card, &Surface { material: MATERIAL, fill: None, radius: RADIUS, edge: true, glass, ink: Ink::Light });
    card.draw(&title, PAD - text::PAD, PAD - text::PAD, 1.0);

    let mut y = PAD + title_h + GAP;
    let mut rects = Vec::with_capacity(items.len());
    for (item, name) in items.iter().zip(&names) {
        let pw = item_w(name);
        let (x0, y0) = (PAD as f32, y as f32);
        card.paint(PILL_FILL, picture::rounded_rect(x0, y0, x0 + pw as f32, y0 + PILL as f32, [PILL as f32 / 2.0; 4]));
        let sx = (PAD + PILL_PAD) as f32;
        let sy = (y + (PILL - SWATCH) / 2) as f32;
        card.paint(item.colour, picture::rounded_rect(sx, sy, sx + SWATCH as f32, sy + SWATCH as f32, [SWATCH_RADIUS; 4]));
        let tx = PAD + PILL_PAD + SWATCH + SWATCH_GAP;
        card.draw(name, tx - text::PAD, y + (PILL - line(name)) / 2 - text::PAD, 1.0);
        rects.push([PAD, y, pw, PILL]);
        y += PILL + GAP;
    }
    card.draw(&not_now_text, PAD + PILL_PAD - text::PAD, y + (PILL - line(&not_now_text)) / 2 - text::PAD, 1.0);
    let not_now = [PAD, y, not_now_w, PILL];
    Card { picture: card, items: rects, not_now }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn no_text() -> Text {
        Text::new("/nonexistent")
    }

    fn items(n: usize) -> Vec<Item> {
        (0..n).map(|i| Item { name: format!("App {i}"), colour: Colour::rgb(0x1f, 0x6f, 0xd1) }).collect()
    }

    /// A pixel as straight RGB, from the picture's premultiplied BGRA, with its alpha.
    fn rgba(picture: &Picture, x: i32, y: i32) -> ([u8; 3], u8) {
        let [b, g, r, a] = picture.pixel(x, y);
        let straight = |v: u8| if a == 0 { 0 } else { ((u32::from(v) * 255 + u32::from(a) / 2) / u32::from(a)) as u8 };
        ([straight(r), straight(g), straight(b)], a)
    }

    #[test]
    fn the_card_lays_its_pills_out_one_under_the_other() {
        let card = card(&items(2), &mut no_text(), true);
        // No fonts: each text is the empty picture's 1 px and its line.
        assert_eq!(card.items.len(), 2);
        assert_eq!(card.items[0][0], PAD);
        assert_eq!(card.items[1][1] - card.items[0][1], PILL + GAP, "a pill and a gap apart");
        assert_eq!(card.not_now[1] - card.items[1][1], PILL + GAP, "Not now last");
        assert_eq!(card.items[0][3], PILL);
        assert_eq!(card.items[0][2], PILL_PAD + SWATCH + SWATCH_GAP + 1 + PILL_PAD);
        assert_eq!(card.picture.height, card.not_now[1] + PILL + PAD);
    }

    #[test]
    fn the_card_is_its_colour_inside_its_edge() {
        let card = card(&items(1), &mut no_text(), true);
        assert_eq!(card.picture.pixel(0, 0)[3], 0, "its corner is rounded");
        let (inside, alpha) = rgba(&card.picture, card.picture.width / 2, 8);
        assert_eq!((inside, alpha), ([28, 34, 54], 217));
        // A pill is the card with white at 10 % over it, its swatch the app's colour.
        let [x, y, _, _] = card.items[0];
        let swatch = rgba(&card.picture, x + PILL_PAD + SWATCH / 2, y + PILL / 2).0;
        assert_eq!(swatch, [0x1f, 0x6f, 0xd1]);
        let pill = rgba(&card.picture, x + PILL_PAD / 2, y + PILL / 2).0;
        assert_ne!(pill, inside, "the pill is lighter than the card");
        // "Not now" has no fill.
        let [nx, ny, _, _] = card.not_now;
        assert_eq!(rgba(&card.picture, nx + 4, ny + PILL / 2).0, inside);
    }

    #[test]
    fn a_card_offers_only_the_windows_that_fit_in_its_half() {
        // The work area's 672 px: 16 + 17 + 15 rows of 40 + 16 = 649, "Not now" among them.
        assert_eq!(most(672), 14);
        let full = card(&items(most(672)), &mut no_text(), true);
        assert!(full.picture.height <= 672, "{} px tall", full.picture.height);
        assert!(card(&items(most(672) + 1), &mut no_text(), true).picture.height > 672 - GAP);
        assert_eq!(most(40), 0);
    }

    #[test]
    fn with_no_window_the_card_offers_only_not_now() {
        let card = card(&[], &mut no_text(), true);
        assert!(card.items.is_empty());
        // No fonts: the title is the empty picture's line, 17 px for 13 px text.
        assert_eq!(card.not_now, [PAD, PAD + 17 + GAP, PILL_PAD + 1 + PILL_PAD, PILL]);
    }
}
