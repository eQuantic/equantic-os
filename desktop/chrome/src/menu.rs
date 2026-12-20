//! The window menu on the maximise control, as the design canvas's board 20 draws it, and as macOS
//! opens one on its green button: Return to previous size once the window is placed, "Move &
//! resize" (the four halves), "Fill & arrange" (the screen, or two to four windows, the window and
//! the ones right behind it), Centre, and Move to display, dimmed on one display. A foot names what
//! the choice under the pointer does and its keys.
//!
//! The menu is Thick glass: the compositor blurs and saturates what is behind it, and its picture
//! holds the fill, the edge and the rim, the rows and the tiles, or the solid fallback.

use crate::glass::{self, Ink, Material, Surface};
use crate::picture::{self, Colour, Picture};
use crate::snap::Target;
use crate::text::{self, Style, Text, Weight};

/// What the menu does with its window.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Choice {
    /// Back to the size and place it had before it was placed.
    Restore,
    /// One of the four halves: `MOVES`.
    Place(Target),
    Arrange(Arrangement),
    /// The middle of the work area, at the size it has.
    Centre,
    /// To another display: always dimmed while there is one.
    Display,
}

/// The screen filled by the window, or shared with the windows right behind it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Arrangement {
    Fill,
    Two,
    Three,
    Four,
}

/// The halves "Move & resize" offers, in its order.
pub const MOVES: [Target; 4] = [Target::Left, Target::Right, Target::Top, Target::Bottom];

impl Arrangement {
    pub const ALL: [Arrangement; 4] = [Arrangement::Fill, Arrangement::Two, Arrangement::Three, Arrangement::Four];

    /// Where the window goes, then each window behind it, in their stacking order.
    pub fn targets(self) -> &'static [Target] {
        match self {
            Arrangement::Fill => &[Target::Maximise],
            Arrangement::Two => &[Target::Left, Target::Right],
            Arrangement::Three => &[Target::Left, Target::TopRight, Target::BottomRight],
            Arrangement::Four => &[Target::TopLeft, Target::TopRight, Target::BottomLeft, Target::BottomRight],
        }
    }

    /// How many windows behind it the arrangement needs.
    pub fn behind(self) -> usize {
        self.targets().len() - 1
    }
}

impl Choice {
    /// Its name in what the compositor reports.
    pub fn name(self) -> &'static str {
        match self {
            Choice::Restore => "restore",
            Choice::Place(target) => target.name(),
            Choice::Arrange(Arrangement::Fill) => "fill",
            Choice::Arrange(Arrangement::Two) => "two",
            Choice::Arrange(Arrangement::Three) => "three",
            Choice::Arrange(Arrangement::Four) => "four",
            Choice::Centre => "centre",
            Choice::Display => "display",
        }
    }

    /// The keys that do the same without the menu.
    pub fn keys(self) -> &'static str {
        match self {
            Choice::Restore => "Super ↓",
            Choice::Place(Target::Left) => "Super ←",
            Choice::Place(Target::Right) => "Super →",
            Choice::Place(Target::Top) => "Super Alt ↑",
            Choice::Place(_) => "Super Alt ↓",
            Choice::Arrange(Arrangement::Fill) => "Super ↑",
            Choice::Arrange(Arrangement::Two) => "Super Alt 2",
            Choice::Arrange(Arrangement::Three) => "Super Alt 3",
            Choice::Arrange(Arrangement::Four) => "Super Alt 4",
            Choice::Centre => "Super C",
            Choice::Display => "",
        }
    }

    /// Its name, the windows right `behind` the menu's window named where it places them.
    pub fn label(self, behind: &[String]) -> String {
        let name = |i: usize| behind.get(i).map(String::as_str).unwrap_or("another window");
        match self {
            Choice::Restore => "Return to previous size".into(),
            Choice::Place(Target::Left) => "Left half".into(),
            Choice::Place(Target::Right) => "Right half".into(),
            Choice::Place(Target::Top) => "Top half".into(),
            Choice::Place(_) => "Bottom half".into(),
            Choice::Arrange(Arrangement::Fill) => "Fill the screen".into(),
            Choice::Arrange(Arrangement::Two) => format!("Side by side with {}", name(0)),
            Choice::Arrange(Arrangement::Three) => format!("Three, with {} and {}", name(0), name(1)),
            Choice::Arrange(Arrangement::Four) => format!("Four, with {}, {} and {}", name(0), name(1), name(2)),
            Choice::Centre => "Centre".into(),
            Choice::Display => "Move to display".into(),
        }
    }

    /// What the foot says while the pointer is on it.
    pub fn hint(self, behind: &[String]) -> String {
        match self {
            Choice::Display => "Only one display connected".into(),
            Choice::Centre => format!("Centre, same size · {}", self.keys()),
            _ => format!("{} · {}", self.label(behind), self.keys()),
        }
    }
}

/// What the foot says with nothing under the pointer.
pub const IDLE_HINT: &str = "Super Z opens this menu";

/// The menu's glass, Thick as menus are: board 20's own colour at 82 %, blurred 40 and saturated
/// 200 %, inside the glass's edge, its rim at 28 %.
pub const MATERIAL: Material = Material {
    blur: 40.0,
    saturation: 2.0,
    fill: Colour::rgba(28, 34, 54, 0.82),
    highlight: Colour::rgba(255, 255, 255, 0.28),
    shade: None,
    light: 0.72,
};

/// The menu: 308 px wide, padded 8, corners of 16.
pub const WIDTH: i32 = 308;
pub const RADIUS: f32 = 16.0;
const PAD: i32 = 8;
/// A row: 30 px, corners of 8, its glyph 16 px, 10 px in, 10 px before the label.
const ROW: i32 = 30;
const ROW_RADIUS: f32 = 8.0;
const ROW_PAD: i32 = 10;
const GLYPH: f32 = 16.0;
/// A tile: 64 x 46, corners of 9, four across, the screen in it 40 x 28 with corners of 5.
const TILE: (i32, i32) = (64, 46);
const TILE_RADIUS: f32 = 9.0;
const SCREEN: (f32, f32) = (40.0, 28.0);
const SCREEN_RADIUS: f32 = 5.0;
/// The foot: 22 px under a line, 4 px below the rows.
const FOOT: i32 = 22;

const INK: [u8; 3] = [0xee, 0xf1, 0xf8];
const DIMMED: Colour = Colour::rgba(238, 241, 248, 0.38);
const MUTED: [u8; 3] = [0x8f, 0x98, 0xb0];
const FOOT_INK: [u8; 3] = [0xa4, 0xac, 0xc0];
const HOVER: Colour = Colour::rgba(255, 255, 255, 0.14);
const RULE: Colour = Colour::rgba(255, 255, 255, 0.12);
const FOOT_RULE: Colour = Colour::rgba(255, 255, 255, 0.10);
const RING: Colour = Colour::rgba(238, 241, 248, 0.55);
const OTHER_ZONE: Colour = Colour::rgba(238, 241, 248, 0.38);

/// What the menu shows.
#[derive(Clone, Debug, PartialEq)]
pub struct Look {
    /// The window is placed, so Return to previous size comes first.
    pub restore: bool,
    /// How many windows are right behind it, for the arrangements that need them.
    pub behind: usize,
    /// The choice under the pointer, lit.
    pub hover: Option<Choice>,
    /// The foot's text.
    pub hint: String,
    /// Glass, or the solid fallback.
    pub glass: bool,
}

/// The menu, drawn, with where each choice it offers is on it (`[x, y, w, h]`); a dimmed one is not
/// offered.
pub struct Menu {
    pub picture: Picture,
    pub choices: Vec<(Choice, [i32; 4])>,
}

/// A glyph's strokes, in a 24-unit box: lines from point to point.
type Strokes = &'static [((f32, f32), (f32, f32))];

/// Move to display: a screen on its stand.
const DISPLAY_GLYPH: Strokes = &[
    ((4.0, 5.0), (20.0, 5.0)),
    ((20.0, 5.0), (20.0, 16.0)),
    ((20.0, 16.0), (4.0, 16.0)),
    ((4.0, 16.0), (4.0, 5.0)),
    ((9.0, 20.0), (15.0, 20.0)),
    ((12.0, 16.0), (12.0, 20.0)),
];
/// Centre: a square in a square.
const CENTRE_GLYPH: Strokes = &[
    ((4.0, 4.0), (20.0, 4.0)),
    ((20.0, 4.0), (20.0, 20.0)),
    ((20.0, 20.0), (4.0, 20.0)),
    ((4.0, 20.0), (4.0, 4.0)),
    ((9.0, 9.0), (15.0, 9.0)),
    ((15.0, 9.0), (15.0, 15.0)),
    ((15.0, 15.0), (9.0, 15.0)),
    ((9.0, 15.0), (9.0, 9.0)),
];

/// Return to previous size: an arrow back, and a turn under it (board 20's
/// `M9 7 4 12l5 5M4 12h11a5 5 0 0 1 0 10h-2`, its half circle in eight straight steps).
fn restore_glyph() -> Vec<((f32, f32), (f32, f32))> {
    let mut lines = vec![((9.0, 7.0), (4.0, 12.0)), ((4.0, 12.0), (9.0, 17.0)), ((4.0, 12.0), (15.0, 12.0))];
    let steps = 8;
    let point = |i: i32| {
        let a = -std::f32::consts::FRAC_PI_2 + std::f32::consts::PI * i as f32 / steps as f32;
        (15.0 + 5.0 * a.cos(), 17.0 + 5.0 * a.sin())
    };
    lines.extend((0..steps).map(|i| (point(i), point(i + 1))));
    lines.push(((15.0, 22.0), (13.0, 22.0)));
    lines
}

/// Paints `lines`, drawn in a 24-unit box, as 16 px strokes 1.2 px wide with round ends.
fn paint_glyph(picture: &mut Picture, lines: &[((f32, f32), (f32, f32))], x: f32, y: f32, colour: Colour) {
    let scale = GLYPH / 24.0;
    let at = |(px, py): (f32, f32)| (x + px * scale, y + py * scale);
    let strokes: Vec<_> = lines.iter().map(|&(a, b)| picture::segment(at(a), at(b), 1.8 * scale)).collect();
    picture.paint(colour, move |px, py| strokes.iter().map(|s| s(px, py)).fold(0.0, f32::max));
}

/// The menu's height for `look`.
fn height(look: &Look, title: i32) -> i32 {
    let restore = if look.restore { ROW + 9 } else { 0 };
    let section = 4 + title + 2 + 2 + TILE.1 + 6;
    PAD + restore + 2 * section + 7 + 2 * ROW + 5 + FOOT + PAD
}

/// The menu, drawn for `look`.
pub fn draw(look: &Look, fonts: &mut Text) -> Menu {
    let label_style = |rgb| Style { family: "Inter", weight: Weight::NORMAL, size: 13.5, rgb, tabular: false };
    let title_style = Style { family: "Inter", weight: Weight::SEMIBOLD, size: 11.5, rgb: MUTED, tabular: false };
    let keys_style = Style { family: "Inter", weight: Weight::NORMAL, size: 11.0, rgb: MUTED, tabular: false };
    let foot_style = Style { family: "Inter", weight: Weight::NORMAL, size: 11.0, rgb: FOOT_INK, tabular: false };
    let line = |p: &Picture| p.height - 2 * text::PAD;
    let ink_w = |p: &Picture| p.width - 2 * text::PAD;
    let titles = ["Move & resize", "Fill & arrange"].map(|t| fonts.render(t, title_style, None).picture);
    let title_h = line(&titles[0]);

    let mut menu = Picture::new(WIDTH, height(look, title_h));
    let surface = Surface { material: MATERIAL, fill: None, radius: RADIUS, edge: true, glass: look.glass, ink: Ink::Light };
    glass::paint(&mut menu, &surface);
    let mut choices = Vec::new();
    let inner = WIDTH - 2 * PAD;
    let mut y = PAD;

    // A row: lit under the pointer, its glyph, its label, and its end on the right; offered when
    // enabled.
    let row = |menu: &mut Picture, fonts: &mut Text, y: i32, choice: Choice, glyph: &[((f32, f32), (f32, f32))], end: &str, enabled: bool| {
        let rect = [PAD, y, inner, ROW];
        if enabled && look.hover == Some(choice) {
            let (x0, y0) = (PAD as f32, y as f32);
            menu.paint(HOVER, picture::rounded_rect(x0, y0, x0 + inner as f32, y0 + ROW as f32, [ROW_RADIUS; 4]));
        }
        let ink = if enabled { Colour::rgb(INK[0], INK[1], INK[2]) } else { DIMMED };
        paint_glyph(menu, glyph, (PAD + ROW_PAD) as f32, y as f32 + (ROW as f32 - GLYPH) / 2.0, ink);
        let rgb = if enabled { INK } else { [0x8f, 0x95, 0xa3] };
        let label = fonts.render(&choice.label(&[]), label_style(rgb), None).picture;
        let lx = PAD + ROW_PAD + GLYPH as i32 + 10;
        menu.draw(&label, lx - text::PAD, y + (ROW - line(&label)) / 2 - text::PAD, 1.0);
        if !end.is_empty() {
            let end = fonts.render(end, if end == "›" { label_style(rgb) } else { keys_style }, None).picture;
            let ex = PAD + inner - ROW_PAD - ink_w(&end);
            menu.draw(&end, ex - text::PAD, y + (ROW - line(&end)) / 2 - text::PAD, 1.0);
        }
        enabled.then_some((choice, rect))
    };

    if look.restore {
        choices.extend(row(&mut menu, fonts, y, Choice::Restore, &restore_glyph(), "", true));
        y += ROW + 4;
        menu.paint(RULE, picture::rounded_rect((PAD + 6) as f32, y as f32, (PAD + inner - 6) as f32, (y + 1) as f32, [0.0; 4]));
        y += 1 + 4;
    }

    let moves = MOVES.map(|t| (Choice::Place(t), place_zones(t), true));
    let arranges = Arrangement::ALL.map(|a| (Choice::Arrange(a), a.targets().to_vec(), a.behind() <= look.behind));
    for (title, tiles) in titles.iter().zip([moves.to_vec(), arranges.to_vec()]) {
        menu.draw(title, PAD + 10 - text::PAD, y + 4 - text::PAD, 1.0);
        y += 4 + title_h + 2 + 2;
        let span = inner - 8;
        for (i, (choice, zones, enabled)) in tiles.into_iter().enumerate() {
            let x = PAD + 4 + (i as i32 * (span - TILE.0)) / 3;
            let opacity = if enabled { 1.0 } else { 0.4 };
            if enabled && look.hover == Some(choice) {
                let (x0, y0) = (x as f32, y as f32);
                menu.paint(HOVER, picture::rounded_rect(x0, y0, x0 + TILE.0 as f32, y0 + TILE.1 as f32, [TILE_RADIUS; 4]));
            }
            paint_screen(&mut menu, x as f32 + (TILE.0 as f32 - SCREEN.0) / 2.0, y as f32 + (TILE.1 as f32 - SCREEN.1) / 2.0, &zones, opacity);
            if enabled {
                choices.push((choice, [x, y, TILE.0, TILE.1]));
            }
        }
        y += TILE.1 + 6;
    }
    y += 2;
    menu.paint(RULE, picture::rounded_rect((PAD + 6) as f32, y as f32, (PAD + inner - 6) as f32, (y + 1) as f32, [0.0; 4]));
    y += 1 + 4;

    let _ = row(&mut menu, fonts, y, Choice::Display, DISPLAY_GLYPH, "›", false);
    // Move to display is offered only to say why it is dimmed: the foot names the reason.
    choices.push((Choice::Display, [PAD, y, inner, ROW]));
    y += ROW;
    choices.extend(row(&mut menu, fonts, y, Choice::Centre, CENTRE_GLYPH, Choice::Centre.keys(), true));
    y += ROW;

    y += 4;
    menu.paint(FOOT_RULE, picture::rounded_rect(PAD as f32, y as f32, (PAD + inner) as f32, (y + 1) as f32, [0.0; 4]));
    y += 1;
    let foot = fonts.render(&look.hint, foot_style, Some((inner - 2 * ROW_PAD) as f32)).picture;
    menu.draw(&foot, PAD + ROW_PAD - text::PAD, y + (FOOT - line(&foot)) / 2 - text::PAD, 1.0);
    Menu { picture: menu, choices }
}

/// Where a window will land, outlined on the desktop while its choice is under the pointer: the
/// menu's own window in accent (#1F6FD1 at 24 % inside 2 px of #66A9EA), another dashed (white at 6 %
/// inside 2 px of #EEF1F8 at 50 %) and named. `w` x `h` is the outline's size, its corners of 12.
pub fn preview(w: i32, h: i32, main: bool, name: Option<&str>, fonts: &mut Text) -> Picture {
    let mut outline = Picture::new(w.max(1), h.max(1));
    let (fw, fh) = (w as f32, h as f32);
    let outer = picture::rounded_rect(0.0, 0.0, fw, fh, [12.0; 4]);
    let inner = picture::rounded_rect(2.0, 2.0, fw - 2.0, fh - 2.0, [10.0; 4]);
    if main {
        outline.paint(Colour::rgba(0x1f, 0x6f, 0xd1, 0.24), &inner);
        outline.paint(Colour::rgb(0x66, 0xa9, 0xea), picture::minus(&outer, &inner));
    } else {
        outline.paint(Colour::rgba(255, 255, 255, 0.06), &inner);
        // Dashes of 6 px with gaps of 4 along each side, the rounded corners whole.
        let dashed = move |x: f32, y: f32| {
            let along = if y < 12.0 || y > fh - 12.0 { x } else { y };
            let corner = (x < 12.0 || x > fw - 12.0) && (y < 12.0 || y > fh - 12.0);
            if corner || along.rem_euclid(10.0) < 6.0 { 1.0 } else { 0.0 }
        };
        let ring = picture::minus(&outer, &inner);
        outline.paint(Colour::rgba(238, 241, 248, 0.5), move |x, y| ring(x, y) * dashed(x, y));
    }
    if let Some(name) = name {
        let style = Style { family: "Inter", weight: Weight::SEMIBOLD, size: 13.0, rgb: if main { [255; 3] } else { [0xc9, 0xd0, 0xe2] }, tabular: false };
        let text = fonts.render(name, style, Some((w - 40).max(1) as f32)).picture;
        let (tw, th) = (text.width - 2 * text::PAD + 20, text.height - 2 * text::PAD + 8);
        let (lx, ly) = ((w - tw) / 2, (h - th) / 2);
        let (x0, y0) = (lx as f32, ly as f32);
        outline.paint(Colour::rgba(11, 16, 32, 0.7), picture::rounded_rect(x0, y0, x0 + tw as f32, y0 + th as f32, [8.0; 4]));
        outline.draw(&text, lx + 10 - text::PAD, ly + 4 - text::PAD, 1.0);
    }
    outline
}

/// The zone a half fills on the little screen.
fn place_zones(target: Target) -> Vec<Target> {
    vec![target]
}

/// The little screen of a tile: its ring, the window's zone in ink and the others' fainter.
fn paint_screen(menu: &mut Picture, x: f32, y: f32, zones: &[Target], opacity: f32) {
    let (w, h) = SCREEN;
    let outer = picture::rounded_rect(x, y, x + w, y + h, [SCREEN_RADIUS; 4]);
    let inner = picture::rounded_rect(x + 1.5, y + 1.5, x + w - 1.5, y + h - 1.5, [SCREEN_RADIUS - 1.5; 4]);
    menu.paint(RING.faded(opacity), picture::minus(outer, inner));
    for (i, zone) in zones.iter().enumerate() {
        let [zx, zy, zw, zh] = zone.rect([0, 0, 1000, 1000]).map(|v| v as f32 / 1000.0);
        let (x0, y0) = (x + zx * w + 2.0, y + zy * h + 2.0);
        let (x1, y1) = (x + (zx + zw) * w - 2.0, y + (zy + zh) * h - 2.0);
        let colour = if i == 0 { Colour::rgb(INK[0], INK[1], INK[2]) } else { OTHER_ZONE };
        menu.paint(colour.faded(opacity), picture::rounded_rect(x0, y0, x1, y1, [2.0; 4]));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn no_text() -> Text {
        Text::new("/nonexistent")
    }

    fn look(restore: bool, behind: usize) -> Look {
        Look { restore, behind, hover: None, hint: IDLE_HINT.into(), glass: true }
    }

    #[test]
    fn the_menu_offers_the_halves_the_arrangements_and_centre() {
        let menu = draw(&look(false, 3), &mut no_text());
        let offered: Vec<Choice> = menu.choices.iter().map(|(c, _)| *c).collect();
        for t in MOVES {
            assert!(offered.contains(&Choice::Place(t)), "{t:?}");
        }
        for a in Arrangement::ALL {
            assert!(offered.contains(&Choice::Arrange(a)), "{a:?}");
        }
        assert!(offered.contains(&Choice::Centre));
        assert!(!offered.contains(&Choice::Restore), "nothing to return to");
        assert_eq!(menu.picture.width, WIDTH);
    }

    #[test]
    fn return_to_previous_size_comes_first_once_placed() {
        let placed = draw(&look(true, 0), &mut no_text());
        let (first, rect) = placed.choices[0];
        assert_eq!(first, Choice::Restore);
        assert_eq!(rect, [PAD, PAD, WIDTH - 2 * PAD, ROW]);
        let plain = draw(&look(false, 0), &mut no_text());
        assert_eq!(placed.picture.height - plain.picture.height, ROW + 9, "a row, and its rule with its margins");
    }

    #[test]
    fn an_arrangement_waits_for_the_windows_it_places() {
        let alone = draw(&look(false, 0), &mut no_text());
        let offered = |m: &Menu, a| m.choices.iter().any(|(c, _)| *c == Choice::Arrange(a));
        assert!(offered(&alone, Arrangement::Fill));
        assert!(!offered(&alone, Arrangement::Two));
        let two = draw(&look(false, 1), &mut no_text());
        assert!(offered(&two, Arrangement::Two) && !offered(&two, Arrangement::Three));
    }

    #[test]
    fn the_four_tiles_of_a_section_span_its_width_evenly() {
        let menu = draw(&look(false, 3), &mut no_text());
        let xs: Vec<i32> =
            menu.choices.iter().filter(|(c, _)| matches!(c, Choice::Place(_))).map(|(_, r)| r[0]).collect();
        assert_eq!(xs.first(), Some(&(PAD + 4)));
        assert_eq!(xs.last().map(|x| x + TILE.0), Some(WIDTH - PAD - 4), "the last tile ends 4 px in");
        let gaps: Vec<i32> = xs.windows(2).map(|w| w[1] - w[0]).collect();
        assert!(gaps.iter().all(|g| (g - gaps[0]).abs() <= 1), "{gaps:?}");
    }

    #[test]
    fn the_hovered_tile_is_lit() {
        let lit = draw(&Look { hover: Some(Choice::Place(Target::Left)), ..look(false, 3) }, &mut no_text());
        let plain = draw(&look(false, 3), &mut no_text());
        let [x, y, ..] = lit.choices.iter().find(|(c, _)| *c == Choice::Place(Target::Left)).unwrap().1;
        assert_ne!(lit.picture.pixel(x + 3, y + 3), plain.picture.pixel(x + 3, y + 3));
    }

    #[test]
    fn the_foot_names_the_choice_its_windows_and_keys() {
        let behind = ["Terminal".to_string(), "Browser".to_string()];
        assert_eq!(Choice::Place(Target::Left).hint(&behind), "Left half · Super ←");
        assert_eq!(Choice::Arrange(Arrangement::Two).hint(&behind), "Side by side with Terminal · Super Alt 2");
        assert_eq!(Choice::Arrange(Arrangement::Three).hint(&behind), "Three, with Terminal and Browser · Super Alt 3");
        assert_eq!(Choice::Display.hint(&behind), "Only one display connected");
        assert_eq!(Choice::Restore.hint(&[]), "Return to previous size · Super ↓");
        assert_eq!(Choice::Centre.hint(&[]), "Centre, same size · Super C");
    }

    #[test]
    fn a_preview_outlines_the_window_in_accent_and_the_others_dashed() {
        let main = preview(200, 120, true, None, &mut no_text());
        assert_eq!(main.pixel(100, 0)[3], 255, "the accent line");
        let other = preview(200, 120, false, None, &mut no_text());
        // Along the top: a dash, then a gap.
        assert!(other.pixel(52, 0)[3] > 0 && other.pixel(58, 0)[3] == 0, "{:?} {:?}", other.pixel(52, 0), other.pixel(58, 0));
        assert_eq!(Choice::Arrange(Arrangement::Two).name(), "two");
        assert_eq!(Choice::Place(Target::Top).name(), "top");
    }

    #[test]
    fn the_arrangements_place_the_window_first() {
        assert_eq!(Arrangement::Three.targets(), &[Target::Left, Target::TopRight, Target::BottomRight]);
        assert_eq!(Arrangement::Four.behind(), 3);
        assert_eq!(Arrangement::Fill.behind(), 0);
    }
}
