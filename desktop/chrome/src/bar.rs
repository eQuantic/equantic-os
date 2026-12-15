//! The compact titlebar a window's frame starts with, as the design canvas draws it (boards 02 and
//! 03): 32 px tall, top corners rounded to 12, a 1 px edge, the title centred on the window, and the
//! controls on the left.
//!
//! Positions here are the bar's own, from its top-left corner. The bar is the window's content width
//! plus the edge on each side.

use crate::picture::{self, Colour, Picture};
use crate::text::{self, Style, Text};
use cosmic_text::Weight;

/// The bar's height, its top edge included.
pub const HEIGHT: i32 = 32;
/// The width of the edge drawn around a framed window.
pub const EDGE: i32 = 1;
/// The radius of a framed window's corners, the bar's top ones and the window's bottom ones: the
/// compact bar's (the Titlebar board's "Compact 32", 12 px), from the outside of its edge.
pub const RADIUS: i32 = 12;
const CORNER: f32 = RADIUS as f32;

/// A control's square, and its corners' radius.
const CONTROL: i32 = 14;
const CONTROL_RADIUS: f32 = 4.0;
/// From one control to the next: 14 px and a 10 px gap.
const PITCH: i32 = 24;
/// The first control's top-left corner: 12 px inside the edge, centred on the bar's height.
const FIRST_X: i32 = EDGE + 12;
const CONTROL_Y: i32 = (HEIGHT - CONTROL) / 2;
/// Each control answers to a 24 × 24 square around it (WCAG 2.2, 2.5.8), and the squares tile.
const TARGET: i32 = 24;
/// Room kept between the controls and the title.
const TITLE_GAP: i32 = 8;

/// The title: Inter 13 / 600, in the interface's text colour.
const TITLE_FAMILY: &str = "Inter";
const TITLE_SIZE: f32 = 13.0;
const TITLE_RGB: [u8; 3] = [0xee, 0xf1, 0xf8];

/// A pressed control's fill, as a fraction of its own.
const PRESSED: f32 = 0.82;
/// The glyphs' stroke.
const STROKE: f32 = 1.3;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Control {
    Close,
    Minimise,
    Maximise,
}

impl Control {
    pub const ALL: [Control; 3] = [Control::Close, Control::Minimise, Control::Maximise];

    fn index(self) -> i32 {
        match self {
            Control::Close => 0,
            Control::Minimise => 1,
            Control::Maximise => 2,
        }
    }

    /// Whether pressing it does anything. Minimise waits for the dock: a minimised window needs a
    /// place to come back from.
    pub fn enabled(self) -> bool {
        self != Control::Minimise
    }

    /// Its colour on an active window: red, amber and green.
    fn fill(self) -> Colour {
        match self {
            Control::Close => Colour::rgb(0xff, 0x5a, 0x52),
            Control::Minimise => Colour::rgb(0xf5, 0xb8, 0x3d),
            Control::Maximise => Colour::rgb(0x2f, 0xbf, 0x5b),
        }
    }

    /// Its glyph's ink: the fill's hue at 20 % lightness, 78 % opaque.
    fn ink(self) -> Colour {
        match self {
            Control::Close => Colour::rgba(77, 0, 0, 0.78),
            Control::Minimise => Colour::rgba(90, 50, 0, 0.78),
            Control::Maximise => Colour::rgba(0, 60, 15, 0.78),
        }
    }

    /// Its glyph's strokes, on the control's own 14 px grid.
    fn strokes(self) -> &'static [((f32, f32), (f32, f32))] {
        match self {
            Control::Close => &[((4.6, 4.6), (9.4, 9.4)), ((9.4, 4.6), (4.6, 9.4))],
            Control::Minimise => &[((4.0, 7.0), (10.0, 7.0))],
            // A frame's two corners, not arrows.
            Control::Maximise => &[
                ((4.4, 7.4), (4.4, 4.4)),
                ((4.4, 4.4), (7.4, 4.4)),
                ((9.6, 6.6), (9.6, 9.6)),
                ((9.6, 9.6), (6.6, 9.6)),
            ],
        }
    }

    /// Its square's top-left corner on the bar.
    fn origin(self) -> (i32, i32) {
        (FIRST_X + self.index() * PITCH, CONTROL_Y)
    }
}

/// Neutral: the controls of a window that is not active.
const NEUTRAL: Colour = Colour::rgba(255, 255, 255, 0.36);

/// The bar's background, the edge's colour, and the title's opacity, active or not: an inactive
/// window's glass flattens and its title fades to half.
fn background(active: bool) -> Colour {
    Colour::rgba(20, 24, 38, if active { 0.80 } else { 0.70 })
}

/// The edge around a framed window, the bar's included.
pub fn edge(active: bool) -> Colour {
    Colour::rgba(255, 255, 255, if active { 0.16 } else { 0.10 })
}

fn title_opacity(active: bool) -> f32 {
    if active { 1.0 } else { 0.5 }
}

/// What a bar shows. Two bars that look the same are the same picture.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Look {
    /// The bar's width: the window's content and the edge on each side.
    pub width: i32,
    pub title: String,
    /// The window holds the keyboard.
    pub active: bool,
    /// The pointer is over the controls: their glyphs show, and an inactive window's controls take
    /// their colours.
    pub hover: bool,
    /// The control the button is down on.
    pub pressed: Option<Control>,
    /// The window fills the work area: square corners.
    pub maximised: bool,
}

/// The control whose target is at (x, y) on the bar.
pub fn control_at(x: i32, y: i32) -> Option<Control> {
    Control::ALL.into_iter().find(|c| {
        let (cx, cy) = c.origin();
        let (tx, ty) = (cx + CONTROL / 2 - TARGET / 2, cy + CONTROL / 2 - TARGET / 2);
        (tx..tx + TARGET).contains(&x) && (ty..ty + TARGET).contains(&y)
    })
}

/// The bar, drawn.
pub fn draw(look: &Look, text: &mut Text) -> Picture {
    let mut bar = Picture::new(look.width, HEIGHT);
    let (w, h) = (look.width as f32, HEIGHT as f32);
    let corner = if look.maximised { 0.0 } else { CORNER };

    // The background, then the edge over it along the top and down the sides, as a border is drawn
    // over its box's background. The bottom has none: the window's content follows.
    let outer = picture::rounded_rect(0.0, 0.0, w, h + CORNER, [corner, corner, 0.0, 0.0]);
    bar.paint(background(look.active), &outer);
    let e = EDGE as f32;
    let inner_corner = (corner - e).max(0.0);
    let inner = picture::rounded_rect(e, e, w - e, h + CORNER, [inner_corner, inner_corner, 0.0, 0.0]);
    bar.paint(edge(look.active), picture::minus(&outer, &inner));

    let lit = look.active || look.hover;
    for control in Control::ALL {
        let (x, y) = control.origin();
        let (x, y) = (x as f32, y as f32);
        let square = picture::rounded_rect(x, y, x + CONTROL as f32, y + CONTROL as f32, [CONTROL_RADIUS; 4]);
        if !control.enabled() {
            // A control the window cannot use is an outline, never hidden, so the cluster keeps its
            // shape.
            let hole = picture::rounded_rect(x + 1.0, y + 1.0, x + CONTROL as f32 - 1.0, y + CONTROL as f32 - 1.0, [
                CONTROL_RADIUS - 1.0;
                4
            ]);
            bar.paint(NEUTRAL, picture::minus(&square, &hole));
            continue;
        }
        let mut fill = if lit { control.fill() } else { NEUTRAL };
        if look.pressed == Some(control) {
            fill = fill.dimmed(PRESSED);
        }
        bar.paint(fill, &square);
        if look.hover {
            for &((ax, ay), (bx, by)) in control.strokes() {
                bar.paint(control.ink(), picture::segment((x + ax, y + ay), (x + bx, y + by), STROKE));
            }
        }
    }

    // The title, centred on the window, kept clear of the controls on both sides so that it stays
    // centred.
    let cluster_end = Control::Maximise.origin().0 + CONTROL + TITLE_GAP;
    let room = look.width - 2 * cluster_end;
    if room > 0 && !look.title.is_empty() {
        let style = Style { family: TITLE_FAMILY, weight: Weight::SEMIBOLD, size: TITLE_SIZE, rgb: TITLE_RGB, tabular: false };
        let title = text.render(&look.title, style, Some(room as f32));
        let (tw, th) = (title.picture.width, title.picture.height);
        // Centred on the ink, not on the picture's margin.
        let ink = tw - 2 * text::PAD;
        let x = (look.width - ink) / 2 - text::PAD;
        let y = (HEIGHT - th + 1) / 2;
        bar.draw(&title.picture, x, y, title_opacity(look.active));
    }
    bar
}

#[cfg(test)]
mod tests {
    use super::*;

    /// No fonts: the bar without its title.
    fn no_text() -> Text {
        Text::new("/nonexistent")
    }

    fn look(active: bool) -> Look {
        Look { width: 322, title: String::new(), active, hover: false, pressed: None, maximised: false }
    }

    /// The pixel at a control's centre, as straight R, G, B.
    fn centre(bar: &Picture, control: Control) -> [u8; 3] {
        let (x, y) = control.origin();
        let [b, g, r, a] = bar.pixel(x + CONTROL / 2, y + CONTROL / 2);
        assert_eq!(a, 255, "a control's fill is opaque");
        [r, g, b]
    }

    #[test]
    fn an_active_window_has_red_amber_green_controls() {
        let bar = draw(&look(true), &mut no_text());
        assert_eq!(centre(&bar, Control::Close), [0xff, 0x5a, 0x52]);
        assert_eq!(centre(&bar, Control::Maximise), [0x2f, 0xbf, 0x5b]);
    }

    #[test]
    fn an_inactive_window_has_neutral_controls_until_the_pointer_comes() {
        let mut text = no_text();
        let bar = draw(&look(false), &mut text);
        let [b, g, r, _] = bar.pixel(FIRST_X + 7, CONTROL_Y + 7);
        assert!(r < 128 && r.abs_diff(b) < 16, "neutral, not red: {r},{g},{b}");
        let bar = draw(&Look { hover: true, ..look(false) }, &mut text);
        // The glyph runs through the centre; beside it, the red shows.
        let [b, g, r, _] = bar.pixel(FIRST_X + 7, CONTROL_Y + 2);
        assert_eq!([r, g, b], [0xff, 0x5a, 0x52]);
    }

    #[test]
    fn a_pressed_control_is_dimmed() {
        let bar = draw(&Look { pressed: Some(Control::Close), ..look(true) }, &mut no_text());
        assert_eq!(centre(&bar, Control::Close), [209, 74, 67]);
    }

    #[test]
    fn minimise_is_an_outline_until_the_dock() {
        let bar = draw(&look(true), &mut no_text());
        let (x, y) = Control::Minimise.origin();
        let middle = bar.pixel(x + CONTROL / 2, y + CONTROL / 2);
        let background = bar.pixel(x + CONTROL + 4, y + CONTROL / 2);
        assert_eq!(middle, background, "nothing drawn inside the outline");
        assert_ne!(bar.pixel(x, y + CONTROL / 2), background, "the outline is drawn");
        assert!(!Control::Minimise.enabled());
    }

    #[test]
    fn the_corners_are_rounded_unless_maximised() {
        let mut text = no_text();
        assert_eq!(draw(&look(true), &mut text).pixel(0, 0)[3], 0);
        let bar = draw(&Look { maximised: true, ..look(true) }, &mut text);
        // The edge at 16 % over the background at 80 %: square, so the corner pixel is covered.
        assert_eq!(bar.pixel(0, 0)[3], 212);
    }

    #[test]
    fn the_glyphs_show_only_under_the_pointer() {
        let mut text = no_text();
        let (x, y) = Control::Close.origin();
        let at_rest = draw(&look(true), &mut text).pixel(x + 7, y + 7);
        let hovered = draw(&Look { hover: true, ..look(true) }, &mut text).pixel(x + 7, y + 7);
        assert_ne!(at_rest, hovered, "the cross crosses the centre");
    }

    #[test]
    fn each_control_answers_to_its_24_px_target() {
        let (x, y) = Control::Close.origin();
        let (cx, cy) = (x + 7, y + 7);
        assert_eq!(control_at(cx, cy), Some(Control::Close));
        assert_eq!(control_at(cx + 11, cy), Some(Control::Close));
        assert_eq!(control_at(cx + 12, cy), Some(Control::Minimise));
        assert_eq!(control_at(cx + 48, cy + 11), Some(Control::Maximise));
        assert_eq!(control_at(cx + 60, cy), None);
        assert_eq!(control_at(cx, cy - 13), None);
    }
}
