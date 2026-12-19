//! Where a window dragged by its bar snaps, as the design canvas's board 10 draws it: the pointer
//! decides, not the window. At the top edge the window maximises; at a side it fills that half of the
//! work area; at a side within 72 px of the work area's top or bottom, that quarter. A target arms
//! once the pointer has stayed on it 150 ms, and a glass outline previews it.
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
            Target::Maximise => (true, true),
        };
        let (top, bottom) = match self {
            Target::TopLeft | Target::TopRight => (true, false),
            Target::BottomLeft | Target::BottomRight => (false, true),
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
