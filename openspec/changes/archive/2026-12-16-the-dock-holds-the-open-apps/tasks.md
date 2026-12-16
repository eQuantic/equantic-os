# Tasks

## 1. eqos-chrome

- [x] 1.1 The dock's picture: the solid bar inside its edge, the tiles in order with their letter and colour, the running dot, the raised tile and the pressed one; the tiles' targets. Verify: unit tests read the background, the edge, each tile's colour, the dot, the raised and pressed tiles, and the targets across the gaps
- [x] 1.2 The label above the tile under the pointer. Verify: a unit test reads its background and rounded corners
- [x] 1.3 The titlebar's minimise control enabled: amber on the active window. Verify: a unit test reads its amber

## 2. The compositor

- [x] 2.1 The dock drawn above every window, one tile per app in the order the apps opened, named from `apps.rs`, which the top bar now shares. Verify: the desktop test's reference picture of the dock with three tiles, and its dots
- [x] 2.2 Hover, press and release on a tile; the app's front window raised with the keyboard. Verify: the reference picture of the raised tile and its label, and the dma-buf and GL windows switched from the dock with the top bar naming each
- [x] 2.3 Minimise from the control and `set_minimized`, back from the tile; `wm_capabilities` offers maximise and minimise. Verify: the desktop test minimises the software window, reads the desktop and the one-tile dock, and brings it back
- [x] 2.4 The work area less the dock's reserve. Verify: every window step at its new place, maximise at `0,60,1280x640` with the desktop below it

## 3. Documentation and the rest

- [x] 3.1 The probes' desktop entries, checked by their recipes
- [x] 3.2 Every image's `./eqos test` passes: minimal, base, desktop, disk; each new reference picture fails on a wrong dock
- [x] 3.3 README and the wiki in all five languages, on the wiki branch `feat/the-dock-holds-the-open-apps`
