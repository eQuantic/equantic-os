//! The top bar, as the design canvas draws it (board 07): 28 px across the top of the screen, the
//! eQuantic symbol in its corner, the active app's name, and the clock on the right.
//!
//! The bar is Regular glass: the compositor blurs and saturates what is behind it, and the bar's
//! picture holds the fill, the rim and what the bar shows, or the solid fallback without the blur.
//! Its tint follows what is behind it: the fill, and the ink of its text and symbol.

use crate::glass::{self, Surface, Tint};
use crate::picture::Picture;
use crate::symbol::Symbol;
use crate::text::{self, Style, Text, Weight};

/// The bar's height.
pub const HEIGHT: i32 = 28;

/// The bar's glass.
pub const MATERIAL: glass::Material = glass::REGULAR;

/// The symbol: 22 px, its box 11 px from the left (the bar's 14 px margin less the 3 px the design
/// lets it overhang), centred on the bar's height.
const SYMBOL_SIZE: f32 = 22.0;
const SYMBOL_X: f32 = 11.0;
/// Where the app's name starts, 20 px after the symbol's box.
const APP_X: i32 = 50;
/// The clock ends this far from the right edge.
const MARGIN: i32 = 14;
/// Room kept between the app's name and the clock.
const GAP: i32 = 20;
const TEXT_SIZE: f32 = 13.0;

/// What the bar shows. Two bars that look the same are the same picture.
#[derive(Clone, Debug, PartialEq)]
pub struct Look {
    pub width: i32,
    /// The active app's name, or nothing.
    pub app: String,
    pub clock: String,
    /// Glass, or the solid fallback.
    pub glass: bool,
    /// The fill and the ink, for what is behind the bar now.
    pub tint: Tint,
}

/// The bar, drawn, with `symbol`, the one for its ink.
pub fn draw(look: &Look, fonts: &mut Text, symbol: &Symbol) -> Picture {
    let mut bar = Picture::new(look.width, HEIGHT);
    let Tint { ink, fill } = look.tint;
    let surface = Surface { material: MATERIAL, fill: Some(fill), radius: 0.0, edge: false, glass: look.glass, ink };
    glass::paint(&mut bar, &surface);
    let rgb = ink.rgb();
    symbol.draw(&mut bar, SYMBOL_X, (HEIGHT as f32 - SYMBOL_SIZE) / 2.0, SYMBOL_SIZE);

    let clock = fonts.render(
        &look.clock,
        Style { family: "Inter", weight: Weight::NORMAL, size: TEXT_SIZE, rgb, tabular: true },
        None,
    );
    let clock_ink = clock.picture.width - 2 * text::PAD;
    let clock_x = look.width - MARGIN - clock_ink;
    bar.draw(&clock.picture, clock_x - text::PAD, centred(clock.picture.height), 1.0);

    let room = clock_x - GAP - APP_X;
    if room > 0 && !look.app.is_empty() {
        let style = Style { family: "Inter", weight: Weight::SEMIBOLD, size: TEXT_SIZE, rgb, tabular: false };
        let app = fonts.render(&look.app, style, Some(room as f32));
        bar.draw(&app.picture, APP_X - text::PAD, centred(app.picture.height), 1.0);
    }
    bar
}

/// Where a picture `height` tall goes to be centred on the bar.
fn centred(height: i32) -> i32 {
    (HEIGHT - height + 1) / 2
}

/// The clock's text, as the design writes it: `Sun 13 Dec 14:32`.
pub fn clock_text(weekday: usize, day: u32, month: usize, hour: u32, minute: u32) -> String {
    const DAYS: [&str; 7] = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];
    const MONTHS: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
    format!("{} {day} {} {hour:02}:{minute:02}", DAYS[weekday % 7], MONTHS[month % 12])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn draw_plain(look: &Look) -> Picture {
        draw(look, &mut Text::new("/nonexistent"), &Symbol::new())
    }

    fn plain(glass: bool) -> Look {
        Look { width: 400, app: String::new(), clock: String::new(), glass, tint: MATERIAL.resting() }
    }

    #[test]
    fn the_bar_is_its_glass_where_nothing_is_drawn() {
        // White at 12 %, premultiplied, with the highlight on top and the shade below.
        let bar = draw_plain(&plain(true));
        assert_eq!(bar.pixel(200, 14), [31, 31, 31, 31]);
        assert_ne!(bar.pixel(200, 0), bar.pixel(200, 14), "the rim's highlight");
        assert_ne!(bar.pixel(200, 27), bar.pixel(200, 14), "the rim's shade");
        // Without the blur, solid.
        let solid = draw_plain(&plain(false));
        assert_eq!(solid.pixel(200, 14), [0x38, 0x28, 0x23, 0xff]);
    }

    #[test]
    fn the_symbol_sits_in_the_corner() {
        let bar = draw_plain(&plain(true));
        let background = bar.pixel(200, 14);
        let inked = (11..33).flat_map(|x| (3..25).map(move |y| (x, y))).filter(|&(x, y)| bar.pixel(x, y) != background).count();
        assert!(inked > 60, "the symbol is drawn in its box: {inked} pixels");
        assert_eq!(bar.pixel(5, 14), background, "nothing left of the symbol's box");
        assert_eq!(bar.pixel(40, 14), background, "nothing between the symbol and the app's name");
    }

    #[test]
    fn the_clock_reads_as_the_design_writes_it() {
        assert_eq!(clock_text(0, 13, 11, 14, 32), "Sun 13 Dec 14:32");
        assert_eq!(clock_text(2, 5, 0, 9, 7), "Tue 5 Jan 09:07");
    }
}
