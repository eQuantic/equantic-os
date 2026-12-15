//! A picture in memory, and shapes painted onto it by coverage.
//!
//! A shape is a function from a point to how much of the pixel around it the shape covers, from 0
//! to 1: its signed distance, turned into coverage over one pixel. That gives antialiased edges to
//! rounded rectangles and strokes without a rasteriser.

/// A colour with its opacity, the alpha not yet applied to the channels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Colour {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: f32,
}

impl Colour {
    pub const fn rgb(r: u8, g: u8, b: u8) -> Self {
        Colour { r, g, b, a: 1.0 }
    }

    pub const fn rgba(r: u8, g: u8, b: u8, a: f32) -> Self {
        Colour { r, g, b, a }
    }

    /// The same colour, its channels scaled by `factor`: a pressed control is dimmed so.
    pub fn dimmed(self, factor: f32) -> Self {
        let scale = |v: u8| (f32::from(v) * factor).round().clamp(0.0, 255.0) as u8;
        Colour { r: scale(self.r), g: scale(self.g), b: scale(self.b), a: self.a }
    }

    /// The same colour at `opacity` times its own.
    pub fn faded(self, opacity: f32) -> Self {
        Colour { a: self.a * opacity, ..self }
    }

    /// As a float colour, its channels premultiplied by its alpha: what a renderer takes.
    pub fn premultiplied(self) -> [f32; 4] {
        let c = |v: u8| f32::from(v) / 255.0 * self.a;
        [c(self.r), c(self.g), c(self.b), self.a]
    }
}

/// Premultiplied ARGB8888: B, G, R, A in memory, row by row, top to bottom.
#[derive(Clone, Debug, PartialEq)]
pub struct Picture {
    pub width: i32,
    pub height: i32,
    pub pixels: Vec<u8>,
}

impl Picture {
    /// A transparent picture.
    pub fn new(width: i32, height: i32) -> Self {
        let (width, height) = (width.max(1), height.max(1));
        Picture { width, height, pixels: vec![0; (width * height * 4) as usize] }
    }

    /// The pixel at (x, y): premultiplied B, G, R, A.
    pub fn pixel(&self, x: i32, y: i32) -> [u8; 4] {
        let i = ((y * self.width + x) * 4) as usize;
        [self.pixels[i], self.pixels[i + 1], self.pixels[i + 2], self.pixels[i + 3]]
    }

    /// Paints `colour` over the picture, each pixel by how much `shape` covers it, measured at the
    /// pixel's centre.
    pub fn paint(&mut self, colour: Colour, shape: impl Fn(f32, f32) -> f32) {
        for y in 0..self.height {
            for x in 0..self.width {
                let coverage = shape(x as f32 + 0.5, y as f32 + 0.5);
                if coverage > 0.0 {
                    self.blend(x, y, colour, coverage.min(1.0));
                }
            }
        }
    }

    /// `colour` over the pixel at (x, y), at `coverage`; nothing outside the picture.
    pub fn paint_pixel(&mut self, x: i32, y: i32, colour: Colour, coverage: f32) {
        if x >= 0 && y >= 0 && x < self.width && y < self.height {
            self.blend(x, y, colour, coverage.clamp(0.0, 1.0));
        }
    }

    /// `colour` over the pixel at (x, y), at `coverage`.
    fn blend(&mut self, x: i32, y: i32, colour: Colour, coverage: f32) {
        let a = colour.a * coverage;
        let i = ((y * self.width + x) * 4) as usize;
        let src = [colour.b, colour.g, colour.r].map(|v| f32::from(v) * a);
        for (k, s) in src.into_iter().enumerate() {
            let d = f32::from(self.pixels[i + k]);
            self.pixels[i + k] = (s + d * (1.0 - a)).round().clamp(0.0, 255.0) as u8;
        }
        let d = f32::from(self.pixels[i + 3]);
        self.pixels[i + 3] = (255.0 * a + d * (1.0 - a)).round().clamp(0.0, 255.0) as u8;
    }

    /// Draws `other` over this picture with its top-left corner at (x, y), at `opacity`.
    pub fn draw(&mut self, other: &Picture, x: i32, y: i32, opacity: f32) {
        for oy in 0..other.height {
            for ox in 0..other.width {
                let (tx, ty) = (x + ox, y + oy);
                if tx < 0 || ty < 0 || tx >= self.width || ty >= self.height {
                    continue;
                }
                let src = other.pixel(ox, oy).map(|v| f32::from(v) * opacity);
                if src[3] == 0.0 {
                    continue;
                }
                let i = ((ty * self.width + tx) * 4) as usize;
                let keep = 1.0 - src[3] / 255.0;
                for (k, s) in src.into_iter().enumerate() {
                    let d = f32::from(self.pixels[i + k]);
                    self.pixels[i + k] = (s + d * keep).round().clamp(0.0, 255.0) as u8;
                }
            }
        }
    }
}

/// Coverage of one pixel by a shape whose signed distance at its centre is `d`: negative inside.
fn coverage(d: f32) -> f32 {
    (0.5 - d).clamp(0.0, 1.0)
}

/// A rectangle from (x0, y0) to (x1, y1) with its corners rounded: top-left, top-right,
/// bottom-right, bottom-left.
pub fn rounded_rect(x0: f32, y0: f32, x1: f32, y1: f32, radii: [f32; 4]) -> impl Fn(f32, f32) -> f32 {
    let (cx, cy) = ((x0 + x1) / 2.0, (y0 + y1) / 2.0);
    let (hw, hh) = ((x1 - x0) / 2.0, (y1 - y0) / 2.0);
    move |x, y| {
        let r = match (x < cx, y < cy) {
            (true, true) => radii[0],
            (false, true) => radii[1],
            (false, false) => radii[2],
            (true, false) => radii[3],
        };
        let qx = (x - cx).abs() - hw + r;
        let qy = (y - cy).abs() - hh + r;
        let outside = (qx.max(0.0).powi(2) + qy.max(0.0).powi(2)).sqrt();
        coverage(outside + qx.max(qy).min(0.0) - r)
    }
}

/// A stroke from `a` to `b`, `width` wide, with round caps.
pub fn segment(a: (f32, f32), b: (f32, f32), width: f32) -> impl Fn(f32, f32) -> f32 {
    move |x, y| {
        let (px, py) = (x - a.0, y - a.1);
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let length = dx * dx + dy * dy;
        let t = if length == 0.0 { 0.0 } else { ((px * dx + py * dy) / length).clamp(0.0, 1.0) };
        let (ex, ey) = (px - dx * t, py - dy * t);
        coverage((ex * ex + ey * ey).sqrt() - width / 2.0)
    }
}

/// Where either shape covers: the more of the two.
pub fn union(a: impl Fn(f32, f32) -> f32, b: impl Fn(f32, f32) -> f32) -> impl Fn(f32, f32) -> f32 {
    move |x, y| a(x, y).max(b(x, y))
}

/// Where `a` covers and `b` does not: a ring, when `b` is `a` inset.
pub fn minus(a: impl Fn(f32, f32) -> f32, b: impl Fn(f32, f32) -> f32) -> impl Fn(f32, f32) -> f32 {
    move |x, y| (a(x, y) - b(x, y)).max(0.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_rounded_rectangle_covers_its_inside_and_leaves_its_corners() {
        let shape = rounded_rect(0.0, 0.0, 20.0, 10.0, [6.0, 0.0, 0.0, 0.0]);
        assert_eq!(shape(10.5, 5.5), 1.0);
        assert_eq!(shape(25.5, 5.5), 0.0);
        // The rounded corner leaves its tip; the square one keeps it.
        assert_eq!(shape(0.5, 0.5), 0.0);
        assert_eq!(shape(19.5, 0.5), 1.0);
    }

    #[test]
    fn an_edge_is_shared_between_the_pixels_it_crosses() {
        let shape = rounded_rect(0.0, 0.0, 10.5, 10.0, [0.0; 4]);
        let c = shape(10.5, 5.5);
        assert!(c > 0.4 && c < 0.6, "{c}");
    }

    #[test]
    fn a_segment_has_round_caps() {
        let shape = segment((2.0, 5.0), (8.0, 5.0), 2.0);
        assert_eq!(shape(5.0, 5.0), 1.0);
        assert_eq!(shape(5.0, 7.5), 0.0);
        assert!(shape(1.0, 5.0) > 0.0, "the cap reaches past the end");
        assert_eq!(shape(0.0, 5.0), 0.0);
    }

    #[test]
    fn paint_puts_a_colour_over_what_is_there() {
        let mut picture = Picture::new(2, 1);
        picture.paint(Colour::rgb(255, 0, 0), |x, _| if x < 1.0 { 1.0 } else { 0.0 });
        assert_eq!(picture.pixel(0, 0), [0, 0, 255, 255]);
        assert_eq!(picture.pixel(1, 0), [0, 0, 0, 0]);
        // Half-opaque white over the red: premultiplied, alpha stays full.
        picture.paint(Colour::rgba(255, 255, 255, 0.5), |_, _| 1.0);
        assert_eq!(picture.pixel(0, 0), [128, 128, 255, 255]);
        assert_eq!(picture.pixel(1, 0), [128, 128, 128, 128]);
    }

    #[test]
    fn a_dimmed_colour_scales_its_channels_only() {
        assert_eq!(Colour::rgb(255, 90, 82).dimmed(0.82), Colour::rgb(209, 74, 67));
    }
}
