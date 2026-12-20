# Proposal

Closes #91, a User Story under #6 (The shell: eQuantic Glass in the compositor), itself under #2
(The desktop).

## Why

The glass (#81) blurs what is behind the top bar and the dock, but their ink and fill stay those of
a dark backdrop: light content under a bar would leave light ink on light glass. Board 07's
"Adaptive tint" answers it, and Apple's HIG asks the same of small glass elements: "symbols and text
on these elements follow a monochromatic color scheme, becoming darker when the underlying content
is light, and lighter when it's dark".

## What Changes

- **The compositor reads what is under each bar**, the top bar, the dock and its label, from the
  backdrop it already blurs: once the backdrop changed, at most four times a second, the reduced
  backdrop under the surface is read back and measured as the glass shows it, saturated.
- **The ink flips** between light (`#EEF1F8`) and dark (`#0E1324`) with the backdrop's mean
  luminance, around the luminance where both inks contrast alike with it (0.178), with a 0.1
  hysteresis so that it never flickers.
- **The glass adds just enough tint for 4.5 : 1** on the worst pixel under the bar: under dark ink a
  white fill from board 07's light bars (45 % on the top bar, 40 % on the dock) up; under light ink
  the material's own fill, or ink-950 where what is behind is too bright for white.
- **What follows the ink**: the top bar's text and its eQuantic symbol (the colour symbol under
  dark ink, as the canvas keeps it for light backgrounds), the dock's running dots and the label's
  text, and, under dark ink, board 07's light bar's edge (white at 70 %) and shade (ink at 6 %).
- **The compositor reports** `EQUANTICOS_GLASS surface=<name> ink=<light|dark> fill=<#rrggbb>@<alpha>`
  when a frame shows a surface with another tint.
- **Two defects found on the way, fixed**:
  - the glass's backdrop drew a framed window's content cut in the wrong place, its rounded cut read
    in the frame's coordinates while the backdrop is drawn offscreen at its region's origin, so a
    window under the dock was missing from its glass;
  - a resize let go of its anchor when the client acked the press's configure (the one that takes a
    snapped window's tiled states away) after the release, so the shared edge's window could stay
    where its old side was.

Parts reached:

- eqos-chrome (`desktop/chrome`): the inks, contrast, the reading of a backdrop and the tint
  (`glass.rs`); the top bar, the dock and its label in their tint; the colour symbol
  (`assets/eqos-symbol-colour.svg`, the canvas's `logo-symbol.svg`);
- the compositor (`desktop/compositor`): reading the backdrops back, the tints, the 4 Hz timer and
  the report (`glass.rs`, `state.rs`, `dock.rs`, `topbar.rs`); the cut moved with where a window is
  drawn (`shape.rs`); the resize's anchor kept until the client caught up (`state.rs`);
- the desktop image's test and its reference pictures.

## Capabilities

- `glass` (modified): the bars' tint follows what is behind them.
- `top-bar` (modified): its ink and symbol follow its tint.
