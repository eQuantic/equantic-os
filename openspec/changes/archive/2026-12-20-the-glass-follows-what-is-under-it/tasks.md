# Tasks

## 1. eqos-chrome

- [x] 1.1 The inks, WCAG's luminance and contrast, the crossover, the ink with its hysteresis, the reading of a backdrop and the least tint for 4.5 : 1. Verify: unit tests for the crossover, the hysteresis, a dark and a light backdrop, the least fill on the worst pixel, ink-950 under light ink, and the light bar's rim
- [x] 1.2 The top bar, the dock and its label drawn in their tint, and the colour symbol. Verify: unit tests read the colour symbol from the canvas's file, and the existing pictures' tests pass in the resting tint

## 2. The compositor

- [x] 2.1 Each bar's backdrop read back after it changed, at most four times a second, with a timer for the last reading, and `EQUANTICOS_GLASS` when a frame shows another tint. Verify: the desktop test reads the top bar and the dock with light ink at boot, and the dock with dark ink over the software window
- [x] 2.2 The window's cut moved with where it is drawn. Verify: the dock's glass shows the window under it; the snap assist's card's reference picture shows the window behind it blurred whole
- [x] 2.3 A resize's anchor kept until the client acked every configure. Verify: the shared edge's step passes where it stopped with the window left at its old side

## 3. Documentation and the rest

- [x] 3.1 Every image this change reaches passes `./eqos test`: desktop (only the desktop image holds the compositor)
- [x] 3.2 README, and the wiki in all five languages (Graphics, Testing, Images, Changelog, Roadmap), on the wiki branch `feat/the-glass-follows-what-is-under-it`
