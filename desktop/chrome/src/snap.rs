//! Where a window dragged by its bar snaps, as the design canvas's board 10 draws it: the pointer
//! decides, not the window. At the top edge the window maximises; at a side it fills that half of the
//! work area; at a side within 72 px of the work area's top or bottom, that quarter. A target arms
//! once the pointer has stayed on it 150 ms, and a glass outline previews it.
//!
//! While no target is under the pointer, a dragged window's sides are pulled onto the lines near
//! them, the board's magnetic edges: the work area's sides and the sides of the windows level with
//! it, within 8 px, each line it takes shown by a guide.
//!
//! Rectangles here are `[x, y, w, h]` on the screen, and a target's rectangle is the framed window's,
//! its bar included.

use crate::picture::{self, Colour, Picture};

/// How close to a side the pointer must come: the board's 2 px, inside the screen's edge.
pub const EDGE: f64 = 2.0;
/// How far from the work area's top and bottom a side gives a quarter instead of a half.
pub const CORNER: f64 = 72.0;
/// How long the pointer stays on a target before it arms.
pub const ARM_MS: u64 = 150;
/// How far a snapped or maximised window's bar is dragged before the window comes back out.
pub const DRAG_OUT: f64 = 3.0;

/// How far a dragged window's side is pulled onto a line.
pub const MAGNET: i32 = 8;
/// How far apart across another window may be and still pull: its sides pull those of a window level
/// with it, overlapping it or within this much.
pub const LEVEL: i32 = 40;

/// A guide: 1 px of accent-300, and a 6 px glow on each side of it (CSS's `0 0 6px`, a Gaussian of
/// sigma 3), out to where the glow fades.
pub const GUIDE_GLOW: i32 = 9;
const GUIDE: Colour = Colour::rgb(0x66, 0xa9, 0xea);

/// The preview: the target inset 6 px, corners of 14, accent-300 at 14 % inside a 2 px rim at 80 %.
pub const PREVIEW_INSET: i32 = 6;
const PREVIEW_RADIUS: f32 = 14.0;
const PREVIEW_RIM: f32 = 2.0;
const PREVIEW_FILL: Colour = Colour::rgba(0x66, 0xa9, 0xea, 0.14);
const PREVIEW_RIM_COLOUR: Colour = Colour::rgba(0x66, 0xa9, 0xea, 0.8);

/// Where a window can snap.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Target {
    Maximise,
    Left,
    Right,
    /// The top and bottom halves: the window menu and the keyboard offer them, no edge does.
    Top,
    Bottom,
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
}

/// The sides of the work area a target touches: the `tiled` states its window is told.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Sides {
    pub left: bool,
    pub right: bool,
    pub top: bool,
    pub bottom: bool,
}

impl Target {
    /// Its name, as the compositor reports it.
    pub fn name(self) -> &'static str {
        match self {
            Target::Maximise => "maximise",
            Target::Left => "left",
            Target::Right => "right",
            Target::Top => "top",
            Target::Bottom => "bottom",
            Target::TopLeft => "top-left",
            Target::TopRight => "top-right",
            Target::BottomLeft => "bottom-left",
            Target::BottomRight => "bottom-right",
        }
    }

    /// The framed window's rectangle, its bar included, in the work area `area`. Halves and quarters
    /// share the odd pixel with the right and bottom ones, so that they tile the area exactly.
    pub fn rect(self, area: [i32; 4]) -> [i32; 4] {
        let [x, y, w, h] = area;
        let (hw, hh) = (w / 2, h / 2);
        match self {
            Target::Maximise => area,
            Target::Left => [x, y, hw, h],
            Target::Right => [x + hw, y, w - hw, h],
            Target::Top => [x, y, w, hh],
            Target::Bottom => [x, y + hh, w, h - hh],
            Target::TopLeft => [x, y, hw, hh],
            Target::TopRight => [x + hw, y, w - hw, hh],
            Target::BottomLeft => [x, y + hh, hw, h - hh],
            Target::BottomRight => [x + hw, y + hh, w - hw, h - hh],
        }
    }

    /// The sides of the work area its rectangle touches.
    pub fn sides(self) -> Sides {
        let (left, right) = match self {
            Target::Left | Target::TopLeft | Target::BottomLeft => (true, false),
            Target::Right | Target::TopRight | Target::BottomRight => (false, true),
            Target::Maximise | Target::Top | Target::Bottom => (true, true),
        };
        let (top, bottom) = match self {
            Target::Top | Target::TopLeft | Target::TopRight => (true, false),
            Target::Bottom | Target::BottomLeft | Target::BottomRight => (false, true),
            Target::Left | Target::Right | Target::Maximise => (true, true),
        };
        Sides { left, right, top, bottom }
    }
}

/// The target the pointer at (x, y) arms, on a screen `width` px wide whose top bar is `top_bar` tall,
/// with the work area `area`. The top edge wins: the pointer in the top bar, or within the board's
/// 2 px below it, maximises.
pub fn target_at(width: i32, top_bar: i32, area: [i32; 4], x: f64, y: f64) -> Option<Target> {
    if y <= f64::from(top_bar) + EDGE {
        return Some(Target::Maximise);
    }
    let left = x <= EDGE;
    let right = x >= f64::from(width - 1) - EDGE;
    if !left && !right {
        return None;
    }
    let (top, bottom) = (f64::from(area[1]), f64::from(area[1] + area[3]));
    Some(match (left, y < top + CORNER, y > bottom - CORNER) {
        (true, true, _) => Target::TopLeft,
        (true, _, true) => Target::BottomLeft,
        (true, _, _) => Target::Left,
        (false, true, _) => Target::TopRight,
        (false, _, true) => Target::BottomRight,
        (false, _, _) => Target::Right,
    })
}

/// Where a dragged window's frame lands, pulled: its top-left corner, and where the guides of the
/// lines it took go, a vertical one at `x` and a horizontal one at `y`. A guide is drawn on the pulled
/// side's own outermost pixel: a right or bottom side's line is one past it, and at the screen's right
/// edge would fall off the screen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Pull {
    pub at: [i32; 2],
    pub x: Option<i32>,
    pub y: Option<i32>,
}

/// Pulls a dragged window's frame `rect` onto the lines near it: the sides of the work area `area`,
/// and the sides of `others` level with it. Across first, then down, with the window's new place
/// across deciding which windows are level with it down.
pub fn pull(rect: [i32; 4], area: [i32; 4], others: &[[i32; 4]]) -> Pull {
    let [mut x, mut y, w, h] = rect;
    let level = |a0: i32, a1: i32, b0: i32, b1: i32| a1.min(b1) - a0.max(b0) > -LEVEL;
    let mut lines: Vec<i32> = vec![area[0], area[0] + area[2]];
    lines.extend(others.iter().filter(|o| level(y, y + h, o[1], o[1] + o[3])).flat_map(|o| [o[0], o[0] + o[2]]));
    let pulled_x = take(x, x + w, &lines);
    if let Some((line, side)) = pulled_x {
        x = if side { line - w } else { line };
    }
    let mut lines: Vec<i32> = vec![area[1], area[1] + area[3]];
    lines.extend(others.iter().filter(|o| level(x, x + w, o[0], o[0] + o[2])).flat_map(|o| [o[1], o[1] + o[3]]));
    let pulled_y = take(y, y + h, &lines);
    if let Some((line, side)) = pulled_y {
        y = if side { line - h } else { line };
    }
    let guide = |(line, far): (i32, bool)| if far { line - 1 } else { line };
    Pull { at: [x, y], x: pulled_x.map(guide), y: pulled_y.map(guide) }
}

/// The line one of a window's two sides, at `near` and `far`, is pulled onto, and whether it is the
/// far side: each takes its nearest line within `MAGNET`, and the nearer pull wins, the near side on a
/// tie.
fn take(near: i32, far: i32, lines: &[i32]) -> Option<(i32, bool)> {
    let nearest = |v: i32| lines.iter().copied().filter(|l| (l - v).abs() <= MAGNET).min_by_key(|l| (l - v).abs());
    match (nearest(near), nearest(far)) {
        (Some(a), Some(b)) if (b - far).abs() < (a - near).abs() => Some((b, true)),
        (Some(a), _) => Some((a, false)),
        (None, Some(b)) => Some((b, true)),
        (None, None) => None,
    }
}

/// A guide `length` long, vertical or across: its 1 px line in the middle of a picture
/// `2 * GUIDE_GLOW + 1` px thick.
pub fn guide(length: i32, vertical: bool) -> Picture {
    let thick = 2 * GUIDE_GLOW + 1;
    let (w, h) = if vertical { (thick, length) } else { (length, thick) };
    let mut picture = Picture::new(w, h);
    for d in -GUIDE_GLOW..=GUIDE_GLOW {
        let alpha = if d == 0 { 1.0 } else { 0.133 * (-(d * d) as f32 / 18.0).exp() };
        let colour = Colour { a: alpha, ..GUIDE };
        for along in 0..length {
            let (x, y) = if vertical { (GUIDE_GLOW + d, along) } else { (along, GUIDE_GLOW + d) };
            picture.paint_pixel(x, y, colour, 1.0);
        }
    }
    picture
}

/// The preview of a target whose rectangle is `w` × `h`: the picture for its inset rectangle.
pub fn preview(w: i32, h: i32) -> Picture {
    let (pw, ph) = (w - 2 * PREVIEW_INSET, h - 2 * PREVIEW_INSET);
    let mut picture = Picture::new(pw, ph);
    let (fw, fh) = (pw as f32, ph as f32);
    let outer = picture::rounded_rect(0.0, 0.0, fw, fh, [PREVIEW_RADIUS; 4]);
    let inner = picture::rounded_rect(PREVIEW_RIM, PREVIEW_RIM, fw - PREVIEW_RIM, fh - PREVIEW_RIM, [PREVIEW_RADIUS - PREVIEW_RIM; 4]);
    picture.paint(PREVIEW_FILL, &inner);
    picture.paint(PREVIEW_RIM_COLOUR, picture::minus(&outer, &inner));
    picture
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The test's screen: 1280 × 800, the 28 px top bar, the work area down to y = 700.
    const AREA: [i32; 4] = [0, 28, 1280, 672];

    fn at(x: f64, y: f64) -> Option<Target> {
        target_at(1280, 28, AREA, x, y)
    }

    #[test]
    fn the_pointer_decides_the_target() {
        assert_eq!(at(640.0, 0.0), Some(Target::Maximise), "the top edge");
        assert_eq!(at(0.0, 10.0), Some(Target::Maximise), "the top bar wins over a side");
        assert_eq!(at(640.0, 30.0), Some(Target::Maximise), "2 px below the top bar");
        assert_eq!(at(640.0, 31.0), None);
        assert_eq!(at(0.0, 400.0), Some(Target::Left));
        assert_eq!(at(2.0, 400.0), Some(Target::Left));
        assert_eq!(at(3.0, 400.0), None, "3 px from the side");
        assert_eq!(at(1279.0, 400.0), Some(Target::Right));
        assert_eq!(at(1277.0, 400.0), Some(Target::Right));
        assert_eq!(at(1276.0, 400.0), None);
        assert_eq!(at(1279.0, 60.0), Some(Target::TopRight), "within 72 px of the work area's top");
        assert_eq!(at(0.0, 99.9), Some(Target::TopLeft));
        assert_eq!(at(0.0, 100.0), Some(Target::Left));
        assert_eq!(at(0.0, 628.1), Some(Target::BottomLeft), "within 72 px of its bottom");
        assert_eq!(at(1279.0, 799.0), Some(Target::BottomRight), "below it, by the dock");
        assert_eq!(at(640.0, 400.0), None);
    }

    #[test]
    fn the_targets_tile_the_work_area() {
        assert_eq!(Target::Maximise.rect(AREA), AREA);
        assert_eq!(Target::Left.rect(AREA), [0, 28, 640, 672]);
        assert_eq!(Target::Right.rect(AREA), [640, 28, 640, 672]);
        assert_eq!(Target::TopLeft.rect(AREA), [0, 28, 640, 336]);
        assert_eq!(Target::TopRight.rect(AREA), [640, 28, 640, 336]);
        assert_eq!(Target::BottomLeft.rect(AREA), [0, 364, 640, 336]);
        assert_eq!(Target::BottomRight.rect(AREA), [640, 364, 640, 336]);
        // An odd area: the right and bottom ones take the odd pixel.
        let odd = [0, 0, 101, 51];
        assert_eq!(Target::Left.rect(odd), [0, 0, 50, 51]);
        assert_eq!(Target::Right.rect(odd), [50, 0, 51, 51]);
        assert_eq!(Target::BottomRight.rect(odd), [50, 25, 51, 26]);
    }

    #[test]
    fn a_target_touches_its_sides() {
        assert_eq!(Target::Left.sides(), Sides { left: true, right: false, top: true, bottom: true });
        assert_eq!(Target::TopRight.sides(), Sides { left: false, right: true, top: true, bottom: false });
        assert_eq!(Target::BottomLeft.sides(), Sides { left: true, right: false, top: false, bottom: true });
        assert_eq!(Target::Maximise.name(), "maximise");
        assert_eq!(Target::BottomRight.name(), "bottom-right");
    }

    #[test]
    fn a_side_near_a_line_is_pulled_onto_it() {
        // 5 px from the work area's left side: pulled onto it, the guide at x = 0.
        let pulled = pull([5, 148, 642, 433], AREA, &[]);
        assert_eq!(pulled, Pull { at: [0, 148], x: Some(0), y: None });
        // 9 px away: free.
        assert_eq!(pull([9, 148, 642, 433], AREA, &[]), Pull { at: [9, 148], x: None, y: None });
        // The right side 3 px from the right edge: pulled out to it.
        assert_eq!(pull([635, 148, 642, 433], AREA, &[]), Pull { at: [638, 148], x: Some(1279), y: None }, "its guide on the screen's last column");
        // Its bottom 4 px above the work area's: pulled down onto it.
        assert_eq!(pull([300, 263, 642, 433], AREA, &[]), Pull { at: [300, 267], x: None, y: Some(699) });
    }

    #[test]
    fn another_window_pulls_when_it_is_level() {
        let other = [700, 100, 400, 300];
        // The window's right side 5 px from the other's left: pulled against it.
        assert_eq!(pull([50, 150, 645, 200], AREA, &[other]).at, [55, 150]);
        // Below the other, but within 40 px across: still level, still pulled.
        assert_eq!(pull([50, 430, 645, 200], AREA, &[other]).x, Some(699));
        // 41 px below it: not level, free.
        assert_eq!(pull([50, 441, 645, 200], AREA, &[other]).x, None);
        // Its top 3 px below the other's bottom, and level across: pulled up against it.
        assert_eq!(pull([800, 403, 200, 100], AREA, &[other]), Pull { at: [800, 400], x: None, y: Some(400) });
    }

    #[test]
    fn the_nearer_pull_wins() {
        // The left side 6 px from x = 0 and the right side 2 px from another window's left: the right
        // side, nearer, wins.
        let other = [658, 100, 200, 600];
        assert_eq!(pull([6, 150, 650, 200], AREA, &[other]), Pull { at: [8, 150], x: Some(657), y: None });
        // A tie goes to the near side.
        let other = [661, 100, 200, 600];
        assert_eq!(pull([3, 150, 655, 200], AREA, &[other]).x, Some(0));
    }

    #[test]
    fn a_guide_is_a_line_with_a_glow() {
        let guide = guide(10, true);
        assert_eq!((guide.width, guide.height), (19, 10));
        assert_eq!(guide.pixel(9, 5), [0xea, 0xa9, 0x66, 0xff], "the line, opaque");
        let glow = |x| guide.pixel(x, 5)[3];
        assert!(glow(8) > glow(6) && glow(6) > glow(3), "the glow fades away from the line");
        assert_eq!(glow(10), glow(8), "evenly on both sides");
        let across = super::guide(10, false);
        assert_eq!((across.width, across.height), (10, 19));
    }

    #[test]
    fn the_preview_is_a_glass_outline_with_a_rim() {
        let preview = preview(640, 672);
        assert_eq!((preview.width, preview.height), (628, 660), "inset 6 px");
        assert_eq!(preview.pixel(0, 0)[3], 0, "its corners are rounded");
        // The rim: accent at 80 %, premultiplied.
        let [b, g, r, a] = preview.pixel(300, 0);
        assert_eq!(a, 204);
        assert_eq!([r, g, b], [0x66, 0xa9, 0xea].map(|v: u8| (f32::from(v) * 0.8).round() as u8));
        // Inside: accent at 14 %.
        assert_eq!(preview.pixel(300, 300)[3], 36);
    }
}
