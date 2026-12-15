# Tasks

## 1. eqos-chrome

- [x] 1.1 The elevation tokens e1 and e2, and the model of a rounded rectangle's Gaussian shadow: the square-cornered blur in closed form, less the corners' cut at a four-point Gauss-Legendre rule. Verify: unit tests against the error function's table, a sharp rectangle's exact blur, a half-plane's, and a slow sum of rows near a corner
- [x] 1.2 The values the desktop test reads, from the model. Verify: a unit test holds them, and an independent computation with an exact error function agrees within a step of colour

## 2. The compositor

- [x] 2.1 The shaders: the shadow, the edge's ring, and the cut of a client's surfaces in the frame's pixels; compiled when the compositor starts, so one that fails stops it. Verify: the desktop test reads the shadow and the corners
- [x] 2.2 The frame: the edge and the shadow kept as pixel shader elements, the shadow by activity, none when maximised; the content cut without its corners in the opaque regions. Verify: the desktop test's pixels at the corners, beside, under and on the bar, and its reference picture of a corner
- [x] 2.3 The hit test on the shape, popups first. Verify: a click in a cut corner reaches the desktop (`EQUANTICOS_TOPBAR app=""`), and the step never runs with the shape test taken out

- [x] 2.4 forge: a screen check whose screenshot cannot be taken after a mismatch fails with the mismatch. Verify: unit tests of the retries, and the desktop test with the content uncut names the corners' pixels in its last step

## 3. Documentation and the rest

- [x] 3.1 Every image's `./eqos test` passes: minimal, base, desktop, disk
- [x] 3.2 README and the wiki in all five languages (Graphics, Testing, Home, Changelog, Roadmap), on the wiki branch `feat/rounded-corners-and-shadows`
