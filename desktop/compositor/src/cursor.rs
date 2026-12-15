//! The pointer, drawn by the compositor until clients set their own: the arrow, and over a window's
//! grips the double-headed arrow of the way it resizes.

use crate::text;
use eqos_chrome::{grip::Direction, pointer};
use smithay::{
    backend::{allocator::Fourcc, renderer::element::memory::MemoryRenderBuffer},
    utils::{Logical, Point, Transform},
};
use std::collections::HashMap;

const WIDTH: i32 = 12;
const HEIGHT: i32 = 19;
const FILL: [u8; 4] = [0xff, 0xff, 0xff, 0xff];
const EDGE: [u8; 4] = [0x1a, 0x1a, 0x1a, 0xff];

/// The arrow's outline, hotspot at (0, 0).
const SHAPE: [(f32, f32); 7] = [(0.0, 0.0), (0.0, 16.0), (4.0, 12.5), (7.0, 18.5), (9.5, 17.5), (6.5, 11.5), (11.5, 11.5)];

fn inside(x: f32, y: f32) -> bool {
    let mut inside = false;
    let mut j = SHAPE.len() - 1;
    for i in 0..SHAPE.len() {
        let (xi, yi) = SHAPE[i];
        let (xj, yj) = SHAPE[j];
        if (yi > y) != (yj > y) && x < (xj - xi) * (y - yi) / (yj - yi) + xi {
            inside = !inside;
        }
        j = i;
    }
    inside
}

/// A white arrow with a dark edge, so it shows on light and dark alike.
pub fn arrow() -> MemoryRenderBuffer {
    let mut pixels = vec![0u8; (WIDTH * HEIGHT * 4) as usize];
    for y in 0..HEIGHT {
        for x in 0..WIDTH {
            let center = |dx: i32, dy: i32| inside((x + dx) as f32 + 0.5, (y + dy) as f32 + 0.5);
            if !center(0, 0) {
                continue;
            }
            let edge = !(center(-1, 0) && center(1, 0) && center(0, -1) && center(0, 1));
            // Argb8888 is B, G, R, A in memory.
            let [r, g, b, a] = if edge { EDGE } else { FILL };
            let i = ((y * WIDTH + x) * 4) as usize;
            pixels[i..i + 4].copy_from_slice(&[b, g, r, a]);
        }
    }
    MemoryRenderBuffer::from_slice(&pixels, Fourcc::Argb8888, (WIDTH, HEIGHT), 1, Transform::Normal, None)
}

/// The pointers over a window's grips, one for each way it resizes, with their hotspots.
pub fn resize_pointers() -> HashMap<Direction, (MemoryRenderBuffer, Point<i32, Logical>)> {
    [Direction::Horizontal, Direction::Vertical, Direction::Falling, Direction::Rising]
        .into_iter()
        .map(|direction| {
            let (picture, (x, y)) = pointer::resize(direction);
            (direction, (text::buffer(&picture), (x, y).into()))
        })
        .collect()
}
