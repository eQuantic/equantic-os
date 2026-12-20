//! How far a window stands off the desktop, as the design canvas's elevation tokens give it
//! (Foundations, "Elevation and motion"): e1 for a window that is not active, e2 for the active one.
//! Each is a CSS box-shadow, black, cast straight down: an offset, a blur radius and an opacity.
//!
//! The compositor draws shadows with a shader (`desktop/compositor/src/shaders/shadow.frag`). This is
//! the same model on the CPU, computed the same way, so the shader can be held to it: the tests here
//! check the model's mathematics, and the desktop's boot test reads the shader's pixels at the
//! values the model gives (`the_desktop_test_reads_these_shadows`).
//!
//! A shadow is the shape blurred by a Gaussian. A Gaussian blurs an interval into a difference of two
//! error functions, and it is separable, so a rectangle with square corners blurs exactly into the
//! product of its width's blur and its height's. A rounded rectangle has no closed form: the model
//! takes the square-cornered rectangle and removes what the corners cut away, row by row, at a few
//! sampled rows in each band of corners. Along the edges the cut blurs to nothing, so the shadow
//! there is exact; only near a corner is it sampled.

use crate::picture;

/// A shadow cast straight down.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Elevation {
    /// How far down the shadow falls, in pixels.
    pub offset: f32,
    /// The blur radius, as CSS gives it: twice the Gaussian's standard deviation.
    pub blur: f32,
    /// The shadow's opacity where it is whole.
    pub opacity: f32,
}

/// e1, a window that is not active: `0 18px 40px rgba(0, 0, 0, .35)`.
pub const INACTIVE: Elevation = Elevation { offset: 18.0, blur: 40.0, opacity: 0.35 };
/// e2, the active window: `0 40px 90px rgba(0, 0, 0, .55)`.
pub const ACTIVE: Elevation = Elevation { offset: 40.0, blur: 90.0, opacity: 0.55 };
/// A menu, board 20's: `0 18px 48px rgba(0, 0, 0, .5)`.
pub const MENU: Elevation = Elevation { offset: 18.0, blur: 48.0, opacity: 0.5 };

/// The rows sampled in each band of corners: the nodes and weights of the four-point Gauss-Legendre
/// rule on [-1, 1]. The bands are as tall as the corners' radius, a fraction of the blur, so four
/// rows are enough.
pub const CORNER_ROWS: [(f32, f32); 4] = [
    (-0.861_136_3, 0.347_854_8),
    (-0.339_981_04, 0.652_145_15),
    (0.339_981_04, 0.652_145_15),
    (0.861_136_3, 0.347_854_8),
];

impl Elevation {
    /// The elevation of a window, active or not.
    pub fn of(active: bool) -> Elevation {
        if active { ACTIVE } else { INACTIVE }
    }

    /// The Gaussian's standard deviation: half the blur radius (CSS Backgrounds and Borders 3, on
    /// `box-shadow`).
    pub fn sigma(&self) -> f32 {
        self.blur / 2.0
    }

    /// How far past the shape it is cast from a shadow can be seen: three standard deviations. The
    /// rest is under 0.14 % of its opacity, less than a step of 8-bit colour.
    pub fn reach(&self) -> i32 {
        (3.0 * self.sigma()).ceil() as i32
    }

    /// The rectangle a shadow is drawn in, for a shape at `shape` (x, y, width, height): the shape
    /// moved down by the offset, and the reach around it.
    pub fn bounds(&self, shape: [i32; 4]) -> [i32; 4] {
        let [x, y, w, h] = shape;
        let reach = self.reach();
        [x - reach, y + self.offset.round() as i32 - reach, w + 2 * reach, h + 2 * reach]
    }

    /// The shadow's opacity at the point (x, y), cast by a shape at `shape` (x, y, width, height)
    /// with corners of `radius`. A shadow is seen only outside the shape that casts it, as a CSS
    /// box-shadow is.
    pub fn alpha(&self, shape: [f32; 4], radius: f32, x: f32, y: f32) -> f32 {
        let [sx, sy, w, h] = shape;
        let radius = radius.min(w / 2.0).min(h / 2.0);
        let fallen = [sx, sy + self.offset, w, h];
        let outside = 1.0 - picture::rounded_rect(sx, sy, sx + w, sy + h, [radius; 4])(x, y);
        self.opacity * blurred(fallen, radius, self.sigma(), x, y) * outside
    }
}

/// A rounded rectangle at `rect` (x, y, width, height) blurred by a Gaussian of `sigma`, at (x, y):
/// 1 deep inside, 0 far outside.
pub fn blurred(rect: [f32; 4], radius: f32, sigma: f32, x: f32, y: f32) -> f32 {
    let [rx, ry, w, h] = rect;
    let (half_w, half_h) = (w / 2.0, h / 2.0);
    let radius = radius.min(half_w).min(half_h);
    // From the rectangle's centre.
    let (px, py) = (x - rx - half_w, y - ry - half_h);
    let across = row(px, half_w, sigma);
    // The rectangle with square corners, exactly.
    let mut value = across * row(py, half_h, sigma);
    // Less what the corners cut away. In a band of corners each row is shorter by the curve at each
    // end; the same rows above and below. The rows are taken by the angle around the corner, not by
    // the height, where the curve's slope runs off to infinity at the edge, at the angles of a
    // four-point Gauss-Legendre rule.
    for (node, weight) in CORNER_ROWS {
        let angle = std::f32::consts::FRAC_PI_4 * (1.0 + node);
        let (sin, cos) = angle.sin_cos();
        let dy = half_h - radius + radius * sin;
        let half_width = half_w - radius + radius * cos;
        let cut = across - row(px, half_width, sigma);
        // The height of band this row stands for: d(r sin θ) = r cos θ dθ, and dθ = π/4 per unit
        // of the rule's interval.
        let height = radius * cos * std::f32::consts::FRAC_PI_4 * weight;
        value -= cut * (gaussian(py - dy, sigma) + gaussian(py + dy, sigma)) * height;
    }
    value.max(0.0)
}

/// How much of a row from -half_width to half_width a Gaussian of `sigma` blurs onto x.
fn row(x: f32, half_width: f32, sigma: f32) -> f32 {
    cdf((x + half_width) / sigma) - cdf((x - half_width) / sigma)
}

/// The Gaussian's density at `d`.
fn gaussian(d: f32, sigma: f32) -> f32 {
    (-0.5 * (d / sigma).powi(2)).exp() / (sigma * (2.0 * std::f32::consts::PI).sqrt())
}

/// The standard normal distribution's cumulative function at `z` standard deviations.
pub fn cdf(z: f32) -> f32 {
    0.5 + 0.5 * erf(z * std::f32::consts::FRAC_1_SQRT_2)
}

/// The error function, to 1.5e-7 (Abramowitz and Stegun, Handbook of Mathematical Functions,
/// 7.1.26). The shader computes it the same way: OpenGL ES 2 has no erf of its own.
pub fn erf(x: f32) -> f32 {
    let t = 1.0 / (1.0 + 0.327_591_1 * x.abs());
    let poly = t * (0.254_829_6 + t * (-0.284_496_7 + t * (1.421_413_8 + t * (-1.453_152 + t * 1.061_405_4))));
    (1.0 - poly * (-x * x).exp()).copysign(x)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f32, b: f32, within: f32) -> bool {
        (a - b).abs() <= within
    }

    #[test]
    fn erf_matches_its_table() {
        // Abramowitz and Stegun, table 7.1.
        for (x, want) in [(0.0, 0.0), (0.5, 0.520_499_9), (1.0, 0.842_700_8), (2.0, 0.995_322_3), (-1.0, -0.842_700_8)] {
            assert!(close(erf(x), want, 5e-7), "erf({x}) = {}, not {want}", erf(x));
        }
    }

    #[test]
    fn a_square_cornered_shadow_is_the_product_of_two_blurred_edges() {
        // Without corners the blur of a rectangle is exact: one interval across, one down.
        let rect = [0.0, 0.0, 200.0, 100.0];
        for (x, y) in [(100.0, 50.0), (-10.0, 50.0), (205.0, 110.0), (0.0, 0.0)] {
            let exact = row(x - 100.0, 100.0, 20.0) * row(y - 50.0, 50.0, 20.0);
            assert!(close(blurred(rect, 0.0, 20.0, x, y), exact, 1e-6));
        }
    }

    #[test]
    fn a_long_edge_blurs_to_half_on_its_line() {
        // Far from the corners an edge is a half-plane: half the shadow on the line, a sixth one
        // standard deviation out.
        let rect = [0.0, 0.0, 2000.0, 2000.0];
        assert!(close(blurred(rect, 12.0, 20.0, 1000.0, 2000.0), 0.5, 1e-4));
        assert!(close(blurred(rect, 12.0, 20.0, 1000.0, 2020.0), 0.158_655_3, 1e-4));
        assert!(close(blurred(rect, 12.0, 20.0, 1000.0, 1000.0), 1.0, 1e-4));
    }

    #[test]
    fn rounded_corners_cast_less_than_square_ones_at_the_corner() {
        let rect = [0.0, 0.0, 300.0, 200.0];
        let square = blurred(rect, 0.0, 20.0, -2.0, -2.0);
        let round = blurred(rect, 12.0, 20.0, -2.0, -2.0);
        assert!(round < square, "{round} >= {square}");
        // Along an edge, away from the corners, the radius changes nothing.
        let mid = |r| blurred(rect, r, 20.0, 150.0, -2.0);
        assert!(close(mid(0.0), mid(12.0), 1e-4));
    }

    /// The blur of a rounded rectangle the slow way: the exact blur of each row of the shape, summed
    /// over rows a hundredth of a pixel apart.
    fn by_rows(rect: [f32; 4], radius: f32, sigma: f32, x: f32, y: f32) -> f32 {
        let [rx, ry, w, h] = rect;
        let (half_w, half_h) = (w as f64 / 2.0, h as f64 / 2.0);
        let (px, py) = (f64::from(x - rx) - half_w, f64::from(y - ry) - half_h);
        let r = f64::from(radius);
        let step = 0.01;
        let mut sum = 0.0;
        let mut row_y = -half_h + step / 2.0;
        while row_y < half_h {
            let into = row_y.abs() - (half_h - r);
            let hw = if into <= 0.0 { half_w } else { half_w - r + (r * r - into * into).max(0.0).sqrt() };
            let g = gaussian((py - row_y) as f32, sigma) as f64;
            if g > 1e-12 {
                sum += f64::from(row(px as f32, hw as f32, sigma)) * g * step;
            }
            row_y += step;
        }
        sum as f32
    }

    #[test]
    fn near_a_corner_the_model_matches_the_slow_sum() {
        // Around the bottom-left corner of a window-sized shape, for both elevations' blurs: within
        // a ten-thousandth, under a hundredth of a step of 8-bit colour at the strongest shadow.
        let rect = [0.0, 0.0, 320.0, 233.0];
        for sigma in [20.0, 45.0] {
            for (x, y) in [(-3.5, 236.5), (0.5, 232.5), (6.5, 226.5), (12.5, 250.5), (-20.5, 200.5)] {
                let model = blurred(rect, 12.0, sigma, x, y);
                let slow = by_rows(rect, 12.0, sigma, x, y);
                assert!(close(model, slow, 1e-4), "sigma {sigma} at {x},{y}: {model} against {slow}");
            }
        }
    }

    #[test]
    fn a_shadow_is_seen_only_outside_its_window() {
        let window = [100.0, 100.0, 300.0, 200.0];
        assert_eq!(ACTIVE.alpha(window, 12.0, 250.5, 200.5), 0.0);
        assert!(ACTIVE.alpha(window, 12.0, 250.5, 310.5) > 0.3);
    }

    #[test]
    fn the_shadow_falls_down_and_fades_within_its_reach() {
        let window = [0.0, 0.0, 400.0, 300.0];
        for e in [ACTIVE, INACTIVE] {
            let below = e.alpha(window, 12.0, 200.5, 310.5);
            let above = e.alpha(window, 12.0, 200.5, -10.5);
            assert!(below > above, "{e:?}: below {below}, above {above}");
            let [x, y, w, h] = e.bounds([0, 0, 400, 300]);
            let edge = e.alpha(window, 12.0, 200.5, (y + h) as f32 - 0.5);
            assert!(edge < 0.002 * e.opacity, "{e:?}: {edge} at the bottom of its bounds");
            let side = e.alpha(window, 12.0, x as f32 + 0.5, 150.5);
            assert!(side < 0.002 * e.opacity, "{e:?}: {side} at the left of its bounds");
            assert!(x + w > 400 && y < 0);
        }
        assert!(ACTIVE.alpha(window, 12.0, 200.5, 330.5) > INACTIVE.alpha(window, 12.0, 200.5, 330.5));
    }

    /// The desktop is brand blue, deepened (`DESKTOP` in the compositor), and a shadow is black: a
    /// pixel of shadow is the desktop dimmed by the shadow's opacity there.
    fn on_the_desktop(alpha: f32) -> [u8; 3] {
        [15.0f32, 37.0, 64.0].map(|c| (c * (1.0 - alpha)).round() as u8)
    }

    /// The pixels `images/desktop/image.toml` reads for the shadows, from this model. The software
    /// window's content is at 320,230, 640x400; framed, with its 32 px bar and 1 px edge, its shape
    /// is 319,198, 642x433, with 12 px corners. Each point is a pixel's centre.
    #[test]
    fn the_desktop_test_reads_these_shadows() {
        let window = [319.0, 198.0, 642.0, 433.0];
        // Beside the window, 10 px out of its left edge: inactive, then active.
        assert_eq!(on_the_desktop(INACTIVE.alpha(window, 12.0, 309.5, 430.5)), [13, 33, 57]);
        assert_eq!(on_the_desktop(ACTIVE.alpha(window, 12.0, 309.5, 430.5)), [12, 29, 49]);
        // Under the active window, 29 px below it.
        assert_eq!(on_the_desktop(ACTIVE.alpha(window, 12.0, 640.5, 660.5)), [10, 25, 43]);
        // The corners, cut away: what shows there is the desktop under the shadow.
        assert_eq!(on_the_desktop(ACTIVE.alpha(window, 12.0, 319.5, 630.5)), [12, 29, 50]);
        assert_eq!(on_the_desktop(ACTIVE.alpha(window, 12.0, 960.5, 630.5)), [12, 29, 50]);
        assert_eq!(on_the_desktop(ACTIVE.alpha(window, 12.0, 319.5, 198.5)), [14, 35, 61]);
    }
}
