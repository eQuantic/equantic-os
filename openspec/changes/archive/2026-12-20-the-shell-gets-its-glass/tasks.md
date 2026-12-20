# Tasks

## 1. eqos-chrome

- [x] 1.1 The materials (Thin, Regular), their blur's reach and reduced deviation, CSS's saturation, the colour over a flat backdrop, and the fill, edge and rim painted into a surface's picture, or the solid fallback. Verify: unit tests for saturation, the top bar's and the dock's colour over the desktop, the reach and deviation, and a bar's and a dock's fill and rim, glass and solid
- [x] 1.2 The top bar, the dock, its label and the snap assist's card painted on glass. Verify: unit tests read each one's fill where nothing is drawn, and the solid fallback's

## 2. The compositor

- [x] 2.1 The glass's shaders, compiled at start, and `glass=blur` or `glass=solid` on `EQUANTICOS_COMPOSITOR_READY`. Verify: the desktop test boot reports `glass=blur`
- [x] 2.2 Each surface's backdrop drawn offscreen by its own damage tracker, halved three times, blurred in two Gaussian passes, and drawn back under the surface, saturated and cut to its shape, its commit moving only with a new blur. Verify: the top bar reads `#1f416c` over the desktop, the dock blurs the maximised window's edge into its reference picture, and with the blur turned down the dock's label step fails

## 3. Documentation and the rest

- [x] 3.1 Every image this change reaches passes `./eqos test`: desktop (only the desktop image holds the compositor)
- [x] 3.2 README, and the wiki in all five languages (Graphics, Testing, Images, Changelog, Roadmap), on the wiki branch `feat/the-shell-gets-its-glass`
