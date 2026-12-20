//! eQuantic Glass's materials, as the design system defines them (Foundations, "Glass materials ·
//! thickness scale", and board 07's effects): what lies behind a surface is blurred and saturated,
//! the surface's fill goes over it, and a 1 px rim inside its edge gives the glass its thickness.
//!
//! The blur and the saturation are the compositor's, which sees what is behind; this module paints
//! the rest into the surface's picture, and says what the compositor is to do with the backdrop.
//! Without the blur (a GPU that refuses its shaders), each surface is the design's solid fallback,
//! `SOLID`, with the same edge and rim.

use crate::picture::{self, Colour, Picture};

/// A material: the backdrop's blur (a Gaussian's standard deviation, in pixels, as CSS's `blur()`)
/// and saturation (1 leaves it), the fill over it, and the rim: a highlight along the top inside the
/// edge, and a shade along the bottom.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Material {
    pub blur: f32,
    pub saturation: f32,
    pub fill: Colour,
    pub highlight: Colour,
    pub shade: Option<Colour>,
}

/// Thin: the dock and its label. White at 8 %, blur 20, saturation 160 %, rim 28 %.
pub const THIN: Material = Material {
    blur: 20.0,
    saturation: 1.6,
    fill: Colour::rgba(255, 255, 255, 0.08),
    highlight: Colour::rgba(255, 255, 255, 0.28),
    shade: None,
};

/// Regular: the top bar. White at 12 %, blur 28, saturation 180 %, rim 32 % on top and ink 18 %
/// below.
pub const REGULAR: Material = Material {
    blur: 28.0,
    saturation: 1.8,
    fill: Colour::rgba(255, 255, 255, 0.12),
    highlight: Colour::rgba(255, 255, 255, 0.32),
    shade: Some(Colour::rgba(0x0b, 0x10, 0x20, 0.18)),
};

/// The solid fallback, where there is no blur: the design's colour for reduced transparency.
pub const SOLID: Colour = Colour::rgb(0x23, 0x28, 0x38);

/// A surface's 1 px edge, where it has one: white at 18 %, static.
pub const EDGE: Colour = Colour::rgba(255, 255, 255, 0.18);

/// The backdrop is halved this many times (each halving a 2x2 average) before it is blurred, and
/// blurred at 1 / `2^HALVINGS` of its size.
pub const HALVINGS: u32 = 3;
pub const SCALE: i32 = 1 << HALVINGS;

/// The widest the blur reaches, in its own reduced pixels on either side: three standard
/// deviations of the thickest material the compositor draws.
pub const TAPS: i32 = 16;

impl Material {
    /// How far past the surface the backdrop is read: three standard deviations, where a Gaussian
    /// has all but 0.3 % of its weight, in whole reduced pixels.
    pub fn margin(&self) -> i32 {
        ((3.0 * self.blur / SCALE as f32).ceil() as i32) * SCALE
    }

    /// The Gaussian's standard deviation at the reduced size. The halvings already blur, as a box
    /// `SCALE` pixels wide does (a variance of (SCALE² - 1) / 12), and drawing the reduced picture
    /// back at full size blurs again, as a tent `SCALE` pixels on each side does (SCALE² / 6): the
    /// Gaussian adds what is left of the material's own variance.
    pub fn reduced_blur(&self) -> f32 {
        let s = SCALE as f32;
        let already = (s * s - 1.0) / 12.0 + s * s / 6.0;
        (self.blur * self.blur - already).max(1.0).sqrt() / s
    }
}

/// `rgb` saturated by `s`, as CSS's `saturate()` does it: the Filter Effects specification's colour
/// matrix, on the colour as it is stored, clamped.
pub fn saturate(rgb: [f32; 3], s: f32) -> [f32; 3] {
    let [r, g, b] = rgb;
    let row = |kr: f32, kg: f32, kb: f32| (kr * r + kg * g + kb * b).clamp(0.0, 1.0);
    [
        row(0.213 + 0.787 * s, 0.715 - 0.715 * s, 0.072 - 0.072 * s),
        row(0.213 - 0.213 * s, 0.715 + 0.285 * s, 0.072 - 0.072 * s),
        row(0.213 - 0.213 * s, 0.715 - 0.715 * s, 0.072 + 0.928 * s),
    ]
}

/// What the glass shows over a flat backdrop, where the blur changes nothing: the backdrop
/// saturated, the fill over it.
pub fn over_flat(material: &Material, backdrop: [u8; 3]) -> [u8; 3] {
    let unit = backdrop.map(|v| f32::from(v) / 255.0);
    let saturated = saturate(unit, material.saturation);
    let [fr, fg, fb, fa] = material.fill.premultiplied();
    let fill = [fr, fg, fb];
    let mut out = [0u8; 3];
    for i in 0..3 {
        out[i] = ((fill[i] + saturated[i] * (1.0 - fa)) * 255.0).round() as u8;
    }
    out
}

/// What a glass surface's picture holds under its content.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Surface {
    pub material: Material,
    /// The fill, where the surface's own design gives one in place of the material's.
    pub fill: Option<Colour>,
    /// The corners' radius.
    pub radius: f32,
    /// Whether it has the 1 px edge.
    pub edge: bool,
    /// Whether the compositor blurs what is behind it; if not, the solid fallback.
    pub glass: bool,
}

/// Paints `surface` over the whole of `picture`: the fill, or the solid fallback, within its
/// rounded shape, its edge, and its rim inside the edge.
pub fn paint(picture: &mut Picture, surface: &Surface) {
    let (w, h) = (picture.width as f32, picture.height as f32);
    let r = surface.radius;
    let outer = picture::rounded_rect(0.0, 0.0, w, h, [r; 4]);
    let fill = match (surface.glass, surface.fill) {
        (false, _) => SOLID,
        (true, Some(fill)) => fill,
        (true, None) => surface.material.fill,
    };
    picture.paint(fill, &outer);
    let inset = if surface.edge { 1.0 } else { 0.0 };
    let ri = (r - inset).max(0.0);
    let inner = move |dy: f32| picture::rounded_rect(inset, inset + dy, w - inset, h - inset + dy, [ri; 4]);
    if surface.edge {
        picture.paint(EDGE, picture::minus(&outer, inner(0.0)));
    }
    // CSS's inset shadows of 1 px: what of the shape moved 1 px down leaves uncovered at its top,
    // and moved 1 px up at its bottom.
    picture.paint(surface.material.highlight, picture::minus(inner(0.0), inner(1.0)));
    if let Some(shade) = surface.material.shade {
        picture.paint(shade, picture::minus(inner(0.0), inner(-1.0)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A pixel as straight RGB, from the picture's premultiplied BGRA, with its alpha.
    fn rgba(picture: &Picture, x: i32, y: i32) -> ([u8; 3], u8) {
        let [b, g, r, a] = picture.pixel(x, y);
        let straight = |v: u8| if a == 0 { 0 } else { ((u32::from(v) * 255 + u32::from(a) / 2) / u32::from(a)) as u8 };
        ([straight(r), straight(g), straight(b)], a)
    }

    #[test]
    fn saturation_leaves_grey_alone_and_pushes_colour_away_from_it() {
        let grey = saturate([0.5, 0.5, 0.5], 1.8);
        assert!(grey.iter().all(|v| (v - 0.5).abs() < 1e-5), "{grey:?}");
        assert_eq!(saturate([0.2, 0.4, 0.6], 1.0).map(|v| (v * 1000.0).round()), [200.0, 400.0, 600.0]);
        // The desktop's blue, #0f2540, more blue and less red at 180 %.
        let [r, g, b] = saturate([15.0 / 255.0, 37.0 / 255.0, 64.0 / 255.0], 1.8);
        assert!(r < 15.0 / 255.0 && b > 64.0 / 255.0, "{:?}", [r, g, b]);
    }

    #[test]
    fn the_top_bar_over_the_desktop() {
        // #0f2540 saturated at 180 % is (0, 39, 88), its red clamped; white at 12 % over it.
        assert_eq!(over_flat(&REGULAR, [0x0f, 0x25, 0x40]), [31, 65, 108]);
        assert_eq!(over_flat(&THIN, [0x0f, 0x25, 0x40]), [24, 56, 96]);
    }

    #[test]
    fn the_blur_reaches_three_deviations_and_leaves_the_rest_to_the_gaussian() {
        assert_eq!(REGULAR.margin(), 88, "84 px, in whole eighths");
        assert_eq!(THIN.margin(), 64);
        let reduced = REGULAR.reduced_blur();
        assert!((reduced - (28.0f32 * 28.0 - 5.25 - 10.6667).sqrt() / 8.0).abs() < 1e-3, "{reduced}");
        assert!(3.0 * reduced <= TAPS as f32, "the taps reach three deviations");
    }

    #[test]
    fn glass_is_its_fill_with_a_rim_and_the_fallback_is_solid() {
        let surface = Surface { material: REGULAR, fill: None, radius: 0.0, edge: false, glass: true };
        let mut bar = Picture::new(40, 28);
        paint(&mut bar, &surface);
        // Each layer is stored in 8 bits: the fill's 31, then 31 + 224 x 0.32.
        assert_eq!(rgba(&bar, 20, 0), ([255, 255, 255], 103), "the highlight, white at 32 %, over the fill");
        assert_eq!(rgba(&bar, 20, 10), ([255, 255, 255], 31), "the fill: white at 12 %");
        let (shade, alpha) = rgba(&bar, 20, 27);
        assert_eq!(alpha, 71, "the shade at 18 % over the fill at 12 %");
        assert!(shade[2] < 128, "the shade is ink: {shade:?}");
        let mut solid = Picture::new(40, 28);
        paint(&mut solid, &Surface { glass: false, ..surface });
        assert_eq!(rgba(&solid, 20, 10), ([0x23, 0x28, 0x38], 255));
        assert_eq!(rgba(&solid, 20, 0).1, 255, "the rim over the solid colour");
    }

    #[test]
    fn a_rounded_surface_has_its_edge_and_its_rim_inside_it() {
        let surface = Surface { material: THIN, fill: None, radius: 24.0, edge: true, glass: true };
        let mut dock = Picture::new(200, 72);
        paint(&mut dock, &surface);
        assert_eq!(dock.pixel(0, 0)[3], 0, "the corner is cut");
        assert_eq!(rgba(&dock, 100, 0).1, 62, "the edge, white at 18 %, over the fill's 20");
        // The highlight's row is the first inside the edge; the fill below it.
        let (_, highlight) = rgba(&dock, 100, 1);
        let (_, fill) = rgba(&dock, 100, 30);
        assert_eq!(fill, 20, "white at 8 %");
        assert!(highlight > fill + 40, "{highlight} over {fill}");
        assert_eq!(rgba(&dock, 100, 70).1, fill, "Thin has no shade");
    }
}
