//! Where a framed window is resized from, as the design canvas's board 10 (Window edges and snapping)
//! draws it: each side an 8 px band, 6 px outside the frame and 2 px inside, and each corner a 16 px
//! L that wins over the sides where they meet. Fitts: the target is 8 px wide, not the 1 px edge.

/// How far a side's band reaches outside the frame, and inside it.
pub const OUTSIDE: i32 = 6;
pub const INSIDE: i32 = 2;
/// How far a corner's L reaches along each side, from the frame's corner.
pub const CORNER: i32 = 16;

/// The sides a grip moves: one, or two at a corner.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Edges {
    pub top: bool,
    pub bottom: bool,
    pub left: bool,
    pub right: bool,
}

impl Edges {
    pub const TOP: Edges = Edges { top: true, bottom: false, left: false, right: false };
    pub const BOTTOM: Edges = Edges { top: false, bottom: true, left: false, right: false };
    pub const LEFT: Edges = Edges { top: false, bottom: false, left: true, right: false };
    pub const RIGHT: Edges = Edges { top: false, bottom: false, left: false, right: true };

    pub const fn and(self, other: Edges) -> Edges {
        Edges {
            top: self.top || other.top,
            bottom: self.bottom || other.bottom,
            left: self.left || other.left,
            right: self.right || other.right,
        }
    }

    pub fn is_corner(self) -> bool {
        (self.top || self.bottom) && (self.left || self.right)
    }

    /// The pointer it shows: which way it can move.
    pub fn direction(self) -> Direction {
        match (self.top || self.bottom, self.left || self.right) {
            (true, false) => Direction::Vertical,
            (false, _) => Direction::Horizontal,
            // A diagonal: top-left with bottom-right, top-right with bottom-left.
            (true, true) if self.top == self.left => Direction::Falling,
            (true, true) => Direction::Rising,
        }
    }

    /// The rectangle (x, y, width, height) of this grip's own band or L, around a frame at
    /// `frame` (x, y, width, height): where the pointer finds it, and where it lights up.
    pub fn area(self, frame: [i32; 4]) -> [i32; 4] {
        let [x, y, w, h] = frame;
        let (left, right) = (x - OUTSIDE, x + w + OUTSIDE);
        let (top, bottom) = (y - OUTSIDE, y + h + OUTSIDE);
        // Across: the band's thickness on the side it is on; along: the side less the corners, or
        // the corner's own reach.
        let span = |lo: i32, hi: i32, from_lo: bool, from_hi: bool, out_lo: i32, out_hi: i32| match (from_lo, from_hi) {
            (true, _) => (out_lo, lo + CORNER),
            (_, true) => (hi - CORNER, out_hi),
            _ => (lo + CORNER, hi - CORNER),
        };
        let (x0, x1) = if self.left && !self.is_corner() {
            (left, x + INSIDE)
        } else if self.right && !self.is_corner() {
            (x + w - INSIDE, right)
        } else {
            span(x, x + w, self.left, self.right, left, right)
        };
        let (y0, y1) = if self.top && !self.is_corner() {
            (top, y + INSIDE)
        } else if self.bottom && !self.is_corner() {
            (y + h - INSIDE, bottom)
        } else {
            span(y, y + h, self.top, self.bottom, top, bottom)
        };
        [x0, y0, x1 - x0, y1 - y0]
    }
}

/// The way a resize pointer points.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Direction {
    /// ↔
    Horizontal,
    /// ↕
    Vertical,
    /// ⤡, top-left to bottom-right.
    Falling,
    /// ⤢, bottom-left to top-right.
    Rising,
}

/// The grip at (px, py) around a frame at `frame` (x, y, width, height): a corner's L first, then a
/// side's band, or none.
pub fn at(frame: [i32; 4], px: f64, py: f64) -> Option<Edges> {
    let [x, y, w, h] = frame.map(f64::from);
    let (out, inside, corner) = (f64::from(OUTSIDE), f64::from(INSIDE), f64::from(CORNER));
    // Within the frame grown by the band's outer reach, and not deeper inside than the band.
    if px < x - out || px >= x + w + out || py < y - out || py >= y + h + out {
        return None;
    }
    let near = |p: f64, lo: f64, hi: f64| (p < lo + inside, p >= hi - inside);
    let (left, right) = near(px, x, x + w);
    let (top, bottom) = near(py, y, y + h);
    if !(left || right || top || bottom) {
        return None;
    }
    // A corner's L: on one side's band, and within the corner's reach along it.
    let (along_left, along_right) = (px < x + corner, px >= x + w - corner);
    let (along_top, along_bottom) = (py < y + corner, py >= y + h - corner);
    let edges = Edges {
        top: top || ((left || right) && along_top),
        bottom: bottom || ((left || right) && along_bottom),
        left: left || ((top || bottom) && along_left),
        right: right || ((top || bottom) && along_right),
    };
    Some(edges)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The software window's frame in the desktop test: content 320,230, 640x400, its 32 px bar and
    /// 1 px edge.
    const FRAME: [i32; 4] = [319, 198, 642, 433];

    #[test]
    fn a_side_is_found_six_pixels_out_and_two_in() {
        assert_eq!(at(FRAME, 964.0, 430.0), Some(Edges::RIGHT));
        assert_eq!(at(FRAME, 966.9, 430.0), Some(Edges::RIGHT));
        assert_eq!(at(FRAME, 967.0, 430.0), None, "7 px out is the desktop's");
        assert_eq!(at(FRAME, 959.0, 430.0), Some(Edges::RIGHT), "2 px in");
        assert_eq!(at(FRAME, 958.9, 430.0), None, "deeper in is the window's");
        assert_eq!(at(FRAME, 316.0, 430.0), Some(Edges::LEFT));
        assert_eq!(at(FRAME, 640.0, 195.0), Some(Edges::TOP));
        assert_eq!(at(FRAME, 640.0, 634.0), Some(Edges::BOTTOM));
    }

    #[test]
    fn a_corner_wins_where_two_sides_meet_and_reaches_sixteen_pixels_along_each() {
        let top_left = Edges::TOP.and(Edges::LEFT);
        assert_eq!(at(FRAME, 316.0, 195.0), Some(top_left));
        assert_eq!(at(FRAME, 316.0, 213.0), Some(top_left), "along the left side, within 16 px");
        assert_eq!(at(FRAME, 316.0, 214.0), Some(Edges::LEFT), "past the corner's reach");
        assert_eq!(at(FRAME, 334.0, 195.0), Some(top_left));
        assert_eq!(at(FRAME, 335.0, 195.0), Some(Edges::TOP));
        assert_eq!(at(FRAME, 964.0, 634.0), Some(Edges::BOTTOM.and(Edges::RIGHT)));
        assert_eq!(at(FRAME, 964.0, 200.0), Some(Edges::TOP.and(Edges::RIGHT)));
    }

    #[test]
    fn each_grip_points_its_own_way() {
        assert_eq!(Edges::RIGHT.direction(), Direction::Horizontal);
        assert_eq!(Edges::TOP.direction(), Direction::Vertical);
        assert_eq!(Edges::TOP.and(Edges::LEFT).direction(), Direction::Falling);
        assert_eq!(Edges::BOTTOM.and(Edges::RIGHT).direction(), Direction::Falling);
        assert_eq!(Edges::TOP.and(Edges::RIGHT).direction(), Direction::Rising);
        assert_eq!(Edges::BOTTOM.and(Edges::LEFT).direction(), Direction::Rising);
    }

    #[test]
    fn a_grip_s_area_is_where_it_is_found() {
        for (px, py) in [(964.0, 430.0), (316.0, 195.0), (640.0, 634.0), (964.0, 634.0), (330.0, 199.0), (959.5, 220.0)] {
            let edges = at(FRAME, px, py).unwrap();
            let [x, y, w, h] = edges.area(FRAME);
            let inside = px >= f64::from(x) && px < f64::from(x + w) && py >= f64::from(y) && py < f64::from(y + h);
            assert!(inside, "{edges:?} at {px},{py} is outside its area {:?}", edges.area(FRAME));
        }
        assert_eq!(Edges::RIGHT.area(FRAME), [959, 214, 8, 401]);
        assert_eq!(Edges::TOP.and(Edges::LEFT).area(FRAME), [313, 192, 22, 22]);
    }
}
