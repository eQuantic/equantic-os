//! eQuantic Glass's materials, as the design system defines them (Foundations, "Glass materials ·
//! thickness scale", and board 07's effects): what lies behind a surface is blurred and saturated,
//! the surface's fill goes over it, and a 1 px rim inside its edge gives the glass its thickness.
//!
//! The blur and the saturation are the compositor's, which sees what is behind; this module paints
//! the rest into the surface's picture, and says what the compositor is to do with the backdrop.
//! Without the blur (a GPU that refuses its shaders), each surface is the design's solid fallback,
//! `SOLID`, with the same edge and rim.
//!
//! The bars' tint adapts to what is behind them (board 07's "Adaptive tint"): their ink is light or
//! dark as the backdrop's luminance says, with a hysteresis so that it never flickers, and the fill
//! under it is the least that keeps the ink at 4.5 : 1 on the backdrop's worst pixel.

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
    /// The white fill's least opacity under dark ink, over a light backdrop: board 07's light bars.
    pub light: f32,
}

/// Thin: the dock and its label. White at 8 %, blur 20, saturation 160 %, rim 28 %.
pub const THIN: Material = Material {
    blur: 20.0,
    saturation: 1.6,
    fill: Colour::rgba(255, 255, 255, 0.08),
    highlight: Colour::rgba(255, 255, 255, 0.28),
    shade: None,
    light: 0.40,
};

/// Regular: the top bar. White at 12 %, blur 28, saturation 180 %, rim 32 % on top and ink 18 %
/// below.
pub const REGULAR: Material = Material {
    blur: 28.0,
    saturation: 1.8,
    fill: Colour::rgba(255, 255, 255, 0.12),
    highlight: Colour::rgba(255, 255, 255, 0.32),
    shade: Some(Colour::rgba(0x0b, 0x10, 0x20, 0.18)),
    light: 0.45,
};

/// The solid fallback, where there is no blur: the design's colour for reduced transparency.
pub const SOLID: Colour = Colour::rgb(0x23, 0x28, 0x38);

/// A surface's 1 px edge, where it has one: white at 18 %, and at 70 % under dark ink, as board 07's
/// light dock draws it.
pub const EDGE: Colour = Colour::rgba(255, 255, 255, 0.18);
const LIGHT_EDGE: Colour = Colour::rgba(255, 255, 255, 0.70);
/// The shade along a bar's bottom under dark ink: board 07's light bar, ink at 6 %.
const LIGHT_SHADE: Colour = Colour::rgba(0x0e, 0x13, 0x24, 0.06);

/// The ink a glass surface's text and marks take.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ink {
    Light,
    Dark,
}

impl Ink {
    /// Light, `#EEF1F8`, the design's ink-50; dark, `#0E1324`, its ink-900, as board 07's light bar
    /// writes it.
    pub const fn rgb(self) -> [u8; 3] {
        match self {
            Ink::Light => [0xee, 0xf1, 0xf8],
            Ink::Dark => [0x0e, 0x13, 0x24],
        }
    }

    pub const fn name(self) -> &'static str {
        match self {
            Ink::Light => "light",
            Ink::Dark => "dark",
        }
    }
}

/// A surface's tint: its ink, and the fill over its backdrop.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tint {
    pub ink: Ink,
    pub fill: Colour,
}

/// The contrast the ink keeps with the glass under it: WCAG's 4.5 : 1 for text.
pub const CONTRAST: f32 = 4.5;
/// How far past the crossover the backdrop's luminance goes before the ink flips back.
pub const HYSTERESIS: f32 = 0.1;
/// The most a fill is ever laid on, so that the glass stays glass.
const MOST: f32 = 0.9;
/// The fill that darkens the glass under light ink, where white would be too much: ink-950.
const DARKEN: [u8; 3] = [0x0b, 0x10, 0x20];

/// What the backdrop under a surface reads, as the glass shows it: its mean relative luminance, and
/// its darkest and lightest pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Reading {
    pub mean: f32,
    pub darkest: [u8; 3],
    pub lightest: [u8; 3],
}

/// The reading of `pixels` once saturated by `saturation`, as the glass draws them; none without a
/// pixel.
pub fn read(pixels: impl IntoIterator<Item = [u8; 3]>, saturation: f32) -> Option<Reading> {
    let (mut sum, mut count) = (0.0, 0);
    let (mut darkest, mut lightest) = (([0u8; 3], f32::MAX), ([0u8; 3], f32::MIN));
    for pixel in pixels {
        let shown = saturate(pixel.map(|v| f32::from(v) / 255.0), saturation).map(|v| (v * 255.0).round() as u8);
        let l = luminance(shown);
        sum += l;
        count += 1;
        if l < darkest.1 {
            darkest = (shown, l);
        }
        if l > lightest.1 {
            lightest = (shown, l);
        }
    }
    (count > 0).then(|| Reading { mean: sum / count as f32, darkest: darkest.0, lightest: lightest.0 })
}

/// WCAG's relative luminance of an sRGB colour.
pub fn luminance(rgb: [u8; 3]) -> f32 {
    let linear = |v: u8| {
        let c = f32::from(v) / 255.0;
        if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
    };
    0.2126 * linear(rgb[0]) + 0.7152 * linear(rgb[1]) + 0.0722 * linear(rgb[2])
}

/// WCAG's contrast ratio between two colours.
pub fn contrast(a: [u8; 3], b: [u8; 3]) -> f32 {
    let (la, lb) = (luminance(a), luminance(b));
    (la.max(lb) + 0.05) / (la.min(lb) + 0.05)
}

/// The luminance where the light and the dark ink contrast alike with what is behind them: below
/// it light ink reads better, above it dark.
pub fn crossover() -> f32 {
    ((luminance(Ink::Light.rgb()) + 0.05) * (luminance(Ink::Dark.rgb()) + 0.05)).sqrt() - 0.05
}

/// The ink for a backdrop of `mean` luminance, kept from `previous` until the luminance is half the
/// hysteresis past the crossover.
pub fn ink_for(previous: Option<Ink>, mean: f32) -> Ink {
    let (c, half) = (crossover(), HYSTERESIS / 2.0);
    match previous {
        Some(Ink::Light) if mean < c + half => Ink::Light,
        Some(Ink::Dark) if mean > c - half => Ink::Dark,
        _ if mean > c => Ink::Dark,
        _ => Ink::Light,
    }
}

/// `fill` over `under`, as blending draws it.
fn over(fill: Colour, under: [u8; 3]) -> [u8; 3] {
    let [r, g, b, a] = fill.premultiplied();
    let top = [r, g, b];
    let mut out = [0u8; 3];
    for i in 0..3 {
        out[i] = ((top[i] + f32::from(under[i]) / 255.0 * (1.0 - a)) * 255.0).round() as u8;
    }
    out
}

/// The least opacity, from `from` in hundredths, at which `rgb` over the worst pixel keeps the
/// ink's contrast; the most a fill is laid on when none does.
fn least(rgb: [u8; 3], from: f32, ink: Ink, worst: [u8; 3]) -> f32 {
    let start = (from * 100.0).round() as i32;
    (start..=(MOST * 100.0) as i32)
        .map(|a| a as f32 / 100.0)
        .find(|&a| contrast(ink.rgb(), over(Colour::rgba(rgb[0], rgb[1], rgb[2], a), worst)) >= CONTRAST)
        .unwrap_or(MOST)
}

impl Material {
    /// The tint before anything behind was read: light ink on the material's own fill.
    pub fn resting(&self) -> Tint {
        Tint { ink: Ink::Light, fill: self.fill }
    }

    /// The tint over what `reading` says is behind the surface: its ink, kept from `previous`
    /// within the hysteresis, and the least fill that keeps it at 4.5 : 1 on the worst pixel. Under
    /// dark ink, white from the material's `light`; under light ink, the material's own fill, or,
    /// where what is behind is too bright for it, ink-950.
    pub fn tint(&self, previous: Option<Ink>, reading: &Reading) -> Tint {
        let ink = ink_for(previous, reading.mean);
        let fill = match ink {
            Ink::Dark => Colour::rgba(255, 255, 255, least([255; 3], self.light, ink, reading.darkest)),
            Ink::Light if contrast(ink.rgb(), over(self.fill, reading.lightest)) >= CONTRAST => self.fill,
            Ink::Light => {
                let [r, g, b] = DARKEN;
                Colour::rgba(r, g, b, least(DARKEN, 0.01, ink, reading.lightest))
            }
        };
        Tint { ink, fill }
    }
}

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
    /// The ink on it: under dark ink, its edge and its shade are board 07's light bar's.
    pub ink: Ink,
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
    let dark = surface.ink == Ink::Dark;
    if surface.edge {
        picture.paint(if dark { LIGHT_EDGE } else { EDGE }, picture::minus(&outer, inner(0.0)));
    }
    // CSS's inset shadows of 1 px: what of the shape moved 1 px down leaves uncovered at its top,
    // and moved 1 px up at its bottom.
    picture.paint(surface.material.highlight, picture::minus(inner(0.0), inner(1.0)));
    if let Some(shade) = surface.material.shade.map(|shade| if dark { LIGHT_SHADE } else { shade }) {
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
        let surface = Surface { material: REGULAR, fill: None, radius: 0.0, edge: false, glass: true, ink: Ink::Light };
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
        let surface = Surface { material: THIN, fill: None, radius: 24.0, edge: true, glass: true, ink: Ink::Light };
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

    /// A flat backdrop of `rgb`, read as the glass would show it at `saturation`.
    fn flat(rgb: [u8; 3], saturation: f32) -> Reading {
        read([rgb; 16], saturation).expect("pixels")
    }

    #[test]
    fn the_inks_contrast_alike_at_the_crossover() {
        let c = crossover();
        assert!((c - 0.178).abs() < 0.002, "{c}");
        // At the crossover's grey, light and dark ink contrast alike.
        let grey = (0..=255u8).min_by_key(|&v| ((luminance([v; 3]) - c).abs() * 1e6) as i32).expect("a grey");
        let (light, dark) = (contrast(Ink::Light.rgb(), [grey; 3]), contrast(Ink::Dark.rgb(), [grey; 3]));
        assert!((light - dark).abs() < 0.15, "{light} against {dark}");
        assert!((contrast([255; 3], [0; 3]) - 21.0).abs() < 0.01);
    }

    #[test]
    fn the_ink_flips_only_past_the_hysteresis() {
        let c = crossover();
        assert_eq!(ink_for(None, 0.06), Ink::Light);
        assert_eq!(ink_for(None, 0.78), Ink::Dark);
        assert_eq!(ink_for(Some(Ink::Light), c + 0.04), Ink::Light, "within the band, it stays");
        assert_eq!(ink_for(Some(Ink::Light), c + 0.06), Ink::Dark);
        assert_eq!(ink_for(Some(Ink::Dark), c - 0.04), Ink::Dark, "within the band, it stays");
        assert_eq!(ink_for(Some(Ink::Dark), c - 0.06), Ink::Light);
    }

    #[test]
    fn a_dark_backdrop_keeps_light_ink_on_the_material_s_own_fill() {
        // The desktop's #0f2540: board 07's dark wallpaper, luminance about 0.02.
        let reading = flat([0x0f, 0x25, 0x40], REGULAR.saturation);
        assert!(reading.mean < 0.06, "{}", reading.mean);
        assert_eq!(REGULAR.tint(None, &reading), REGULAR.resting());
    }

    #[test]
    fn a_light_backdrop_turns_the_ink_dark_on_white_from_the_light_bar_s_45_percent() {
        // Board 07's light wallpaper, #e9eef7, luminance about 0.85.
        let reading = flat([0xe9, 0xee, 0xf7], REGULAR.saturation);
        let tint = REGULAR.tint(None, &reading);
        assert_eq!(tint.ink, Ink::Dark);
        assert_eq!(tint.fill, Colour::rgba(255, 255, 255, 0.45));
        // The dock's green under a window, #80b85c: dark ink on white from 40 %.
        let green = THIN.tint(None, &flat([0x80, 0xb8, 0x5c], THIN.saturation));
        assert_eq!(green.ink, Ink::Dark);
        assert!(contrast(Ink::Dark.rgb(), over(green.fill, read([[0x80, 0xb8, 0x5c]], THIN.saturation).unwrap().darkest)) >= CONTRAST);
    }

    #[test]
    fn the_fill_rises_just_enough_for_4_5_to_1_on_the_worst_pixel() {
        // Dark ink kept over a backdrop just past the band's dark side, with a darker pixel in it.
        let reading = Reading { mean: crossover() - 0.04, darkest: [0x50, 0x50, 0x50], lightest: [0x90, 0x90, 0x90] };
        let tint = THIN.tint(Some(Ink::Dark), &reading);
        assert_eq!(tint.ink, Ink::Dark);
        let alpha = |c: Colour| c.premultiplied()[3];
        let enough = contrast(Ink::Dark.rgb(), over(tint.fill, reading.darkest));
        assert!(enough >= CONTRAST, "{enough}");
        let less = Colour::rgba(255, 255, 255, alpha(tint.fill) - 0.01);
        assert!(alpha(tint.fill) <= THIN.light || contrast(Ink::Dark.rgb(), over(less, reading.darkest)) < CONTRAST, "the least");
        // Light ink kept over a backdrop too bright for white: the glass darkens with ink-950.
        let bright = Reading { mean: crossover() + 0.04, darkest: [0x70; 3], lightest: [0x80; 3] };
        let tint = REGULAR.tint(Some(Ink::Light), &bright);
        assert_eq!(tint.ink, Ink::Light);
        assert_ne!(tint.fill, REGULAR.fill);
        assert!(contrast(Ink::Light.rgb(), over(tint.fill, bright.lightest)) >= CONTRAST);
    }

    #[test]
    fn under_dark_ink_the_edge_brightens_and_the_shade_lightens() {
        let surface = Surface { material: REGULAR, fill: Some(Colour::rgba(255, 255, 255, 0.45)), radius: 0.0, edge: false, glass: true, ink: Ink::Dark };
        let mut bar = Picture::new(40, 28);
        paint(&mut bar, &surface);
        let light = Surface { ink: Ink::Light, ..surface };
        let mut lit = Picture::new(40, 28);
        paint(&mut lit, &light);
        assert!(rgba(&bar, 20, 27).0[0] > rgba(&lit, 20, 27).0[0], "board 07's light bar: ink at 6 % below, not 18 %");
    }
}
