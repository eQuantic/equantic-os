//! The pointers the compositor shows over a window's grips (`grip`): a double-headed arrow along the
//! way the grip moves, white with a dark edge like the arrow pointer, so it shows on light and dark
//! alike. Its hotspot is its centre.

use crate::{
    grip::Direction,
    path,
    picture::{self, Colour, Picture},
};

/// The arrow pointing left and right, centred on (0, 0): a head at each end, a shaft between.
const SHAPE: [(f32, f32); 10] = [
    (-9.0, 0.0),
    (-4.5, -4.5),
    (-4.5, -1.5),
    (4.5, -1.5),
    (4.5, -4.5),
    (9.0, 0.0),
    (4.5, 4.5),
    (4.5, 1.5),
    (-4.5, 1.5),
    (-4.5, 4.5),
];

/// The picture's side: the arrow turned any way fits, with its edge.
pub const SIZE: i32 = 25;
const FILL: Colour = Colour::rgb(0xff, 0xff, 0xff);
const EDGE: Colour = Colour::rgb(0x1a, 0x1a, 0x1a);
const EDGE_WIDTH: f32 = 1.4;

/// The pointer for `direction`, and its hotspot in the picture.
pub fn resize(direction: Direction) -> (Picture, (i32, i32)) {
    // Screen coordinates run down: a quarter turn clockwise makes ↔ into ↕, an eighth puts the
    // left head at the top-left.
    let turn: f32 = match direction {
        Direction::Horizontal => 0.0,
        Direction::Vertical => 90.0,
        Direction::Falling => 45.0,
        Direction::Rising => -45.0,
    };
    let (sin, cos) = turn.to_radians().sin_cos();
    let centre = SIZE as f32 / 2.0;
    let points: Vec<(f32, f32)> =
        SHAPE.iter().map(|&(x, y)| (centre + x * cos - y * sin, centre + x * sin + y * cos)).collect();

    let mut picture = Picture::new(SIZE, SIZE);
    let mut data = String::new();
    for (k, (x, y)) in points.iter().enumerate() {
        data += &format!("{} {x} {y} ", if k == 0 { "M" } else { "L" });
    }
    data += "Z";
    let shape = path::parse(&data).expect("the arrow is a closed polygon of absolute lines");
    path::fill(&mut picture, &shape, 1.0, (0.0, 0.0), FILL);
    for k in 0..points.len() {
        let next = points[(k + 1) % points.len()];
        picture.paint(EDGE, picture::segment(points[k], next, EDGE_WIDTH));
    }
    (picture, (SIZE / 2, SIZE / 2))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rgb(picture: &Picture, x: i32, y: i32) -> [u8; 4] {
        let [b, g, r, a] = picture.pixel(x, y);
        [r, g, b, a]
    }

    #[test]
    fn the_arrow_is_white_along_its_shaft_and_dark_at_its_ends() {
        let (p, (hx, hy)) = resize(Direction::Horizontal);
        assert_eq!((hx, hy), (12, 12));
        for dx in [-6, 0, 6] {
            assert_eq!(rgb(&p, hx + dx, hy), [255, 255, 255, 255], "the shaft at {dx}");
        }
        // Above and below the shaft, between the heads: nothing.
        assert_eq!(rgb(&p, hx, hy - 5)[3], 0);
        // The tips carry the edge.
        let [r, _, _, a] = rgb(&p, hx - 9, hy);
        assert!(a > 128 && r < 128, "the left tip is dark: {r} at {a}");
    }

    #[test]
    fn each_direction_turns_the_same_arrow() {
        let (vertical, (hx, hy)) = resize(Direction::Vertical);
        assert_eq!(rgb(&vertical, hx, hy - 6), [255, 255, 255, 255]);
        assert_eq!(rgb(&vertical, hx - 6, hy)[3], 0, "nothing beside a vertical shaft");
        let (falling, _) = resize(Direction::Falling);
        assert_eq!(rgb(&falling, hx - 4, hy - 4), [255, 255, 255, 255], "towards the top-left");
        assert_eq!(rgb(&falling, hx + 4, hy - 4)[3], 0);
        let (rising, _) = resize(Direction::Rising);
        assert_eq!(rgb(&rising, hx + 4, hy - 4), [255, 255, 255, 255], "towards the top-right");
    }
}
