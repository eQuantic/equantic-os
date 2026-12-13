# Design

## 1. The compositor's text stack is Rust: cosmic-text

The compositor needs shaping (ligatures, kerning, scripts other than Latin later), font fallback and
rasterisation. cosmic-text does all three in Rust (rustybuzz for shaping, swash for rasterising,
fontdb for finding fonts), and the COSMIC desktop draws its text with it on the same Smithay base.
FreeType, HarfBuzz and fontconfig are what GTK and Qt use, and they come with the first client
toolkit: built now, nothing would load them and no test would run them.

The toolbox's Rust is 1.85, and cosmic-text has required 1.89 since 0.17.1; 0.17.0 is the last that
builds with it, and Cargo's resolver keeps every dependency on a version 1.85 builds.

## 2. Inter, static weights

The design canvas sets the interface in Inter and code in JetBrains Mono. Only Inter has a use now;
JetBrains Mono comes with the first monospaced text (a terminal). Inter ships a variable font and
static instances; the static TrueType Regular, Medium, SemiBold and Bold go in, so that a weight is a
file and the rendering does not depend on how a variable instance is interpolated.

The release zip has no published checksum. Its sha256 is the one Homebrew's `font-inter` cask records
for the same URL.

## 3. A label, drawn once, under the windows

The label is rasterised once at start into a memory buffer (premultiplied ARGB) and drawn as a render
element behind the windows: front to back, the pointer, the windows, the label. It sits 24 px from
the left edge and 24 px above the bottom one, in white, SemiBold at 20 px.

## 4. Proving text, not pixels

A pixel test passes on any white blob. The test compares the label's region of the screen with a
reference picture of it, pixel by pixel within a tolerance, so a missing label, another font, another
size or another string fails it. The reference is the compositor's own output, looked at once and
committed; it is rewritten only on purpose, with `FORGE_UPDATE_GOLDENS=1`, the way eQuantic.UI keeps
its pins. The compositor's line names the family the font system chose, and the test requires
`font=Inter`: a fallback to another face would otherwise draw text that still looks like text.
