## ADDED Requirements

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
