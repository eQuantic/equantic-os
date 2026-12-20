# glass Specification

## Purpose
How the shell's controls (the top bar, the dock and its label, the snap assist's card) stand on
glass: what is behind them blurred and saturated under their fill and rim, in the design system's
materials, and the solid fallback where the blur cannot run.

## Requirements

### Requirement: The shell's surfaces stand on glass

The compositor SHALL draw under the top bar, the dock, the dock's label and the snap assist's card
what is behind each of them, blurred by a Gaussian of its material's deviation and saturated as CSS's
`saturate()` does, cut to the surface's rounded shape, with the surface's picture over it: its fill,
its 1 px edge where it has one, and its rim, a 1 px highlight along the top inside the edge and, where
the material has one, a shade along the bottom. The materials SHALL be Thin (blur 20, saturation 160 %,
white at 8 %, highlight 28 %) for the dock and its label, Regular (blur 28, saturation 180 %, white at
12 %, highlight 32 %, ink at 18 % below) for the top bar, and, for the card, Regular's blur, saturation
and rim under the card's own colour at 85 %. What is behind a surface SHALL be read again whenever it
changes, as far from the surface as three deviations of its blur.

#### Scenario: The top bar over the desktop

- **WHEN** the desktop image boots in a test boot and nothing but the desktop is behind the top bar
- **THEN** the bar reads `#1f416c` where nothing is drawn: `#0f2540` saturated to 180 % with white at
  12 % over it

#### Scenario: The dock blurs a window's edge

- **WHEN** the software window is maximised, its bottom edge 14 px above the dock
- **THEN** the dock matches its committed reference picture, the window's green blurred into its top
- **AND** with the blur turned down, the step holding the dock's label to its picture fails

### Requirement: Without the blur, the shell's surfaces are solid

Where the glass's shaders do not compile, the compositor SHALL draw the top bar, the dock, its label
and the card solid, `#232838`, with the same edge and rim, and `EQUANTICOS_COMPOSITOR_READY` SHALL end
with `glass=solid`; with the glass, it SHALL end with `glass=blur`.

#### Scenario: The glass is on in a test boot

- **WHEN** the desktop image boots in a test boot
- **THEN** the compositor reports `EQUANTICOS_COMPOSITOR_READY ... glass=blur`

### Requirement: The bars' tint follows what is behind them

For the top bar, the dock and the dock's label, the compositor SHALL read back the blurred backdrop
under the surface, as the glass shows it, once it changed and at most four times a second. The ink
SHALL be dark (`#0E1324`) when the backdrop's mean relative luminance is above the luminance where
the light (`#EEF1F8`) and the dark ink contrast alike with it, and light below it, kept as it was
until the luminance is 0.05 past that point (a hysteresis of 0.1). The fill SHALL be the least that
keeps the ink at 4.5 : 1 on the backdrop's worst pixel: under dark ink, white from 45 % on the top bar
and 40 % on the dock and its label; under light ink, the material's own fill, or ink-950 where white
does not reach 4.5 : 1. The surface's text and marks SHALL take the ink, and under dark ink its edge
SHALL be white at 70 % and its shade ink at 6 %. The compositor SHALL report
`EQUANTICOS_GLASS surface=<top-bar|dock|dock-label> ink=<light|dark> fill=<#rrggbb>@<alpha>` when a
frame shows a surface with another tint.

#### Scenario: Over the desktop

- **WHEN** the desktop image boots in a test boot
- **THEN** the compositor reports the top bar and the dock with light ink on their own fills

#### Scenario: A window under the dock

- **WHEN** the test drags the software window down until its green is under the dock
- **THEN** the compositor reports `EQUANTICOS_GLASS surface=dock ink=dark fill=#ffffff@0.40`, and the
  dock matches its committed reference picture, its dot dark
- **AND** with the ink held light, the dock never turns dark and the test stops there
