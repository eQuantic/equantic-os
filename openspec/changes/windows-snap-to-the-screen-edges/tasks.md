# Tasks

## 1. eqos-chrome

- [x] 1.1 The targets: which one each pointer position arms, and each target's rectangle in the work area. Verify: unit tests for the top bar, both sides, the four corners' bands, the middle, and an odd work area
- [x] 1.2 The preview's picture: inset 6 px, corners of 14, the fill and the rim. Verify: a unit test reads its size, its corner, its rim and its fill

## 2. forge

- [x] 2.1 `hold` and `release` on display steps, refusing a hold without a drag, a release with nothing held, and a drag or click while held. Verify: a unit test parses a held drag and its release; the desktop test reads two previews with the button held

## 3. The compositor

- [x] 3.1 Drags through `start_move`, `drag_moved` and `drag_released`, from the titlebar and for `xdg_toplevel.move`. Verify: the desktop test's existing drags pass
- [x] 3.2 Aiming, the 150 ms timer, the preview under the dragged window and `EQUANTICOS_SNAP_PREVIEW`. Verify: the desktop test reads the left half's and the top-right quarter's previews; with the preview inset 8 px, the step stops with `(320,34) is #0f2540, expected #558fc8`
- [x] 3.3 Snapping with the tiled states of the target's sides, laid out on commit, and `EQUANTICOS_WINDOW_SNAPPED`. Verify: the window at `0,60,640x640` in the left half and `640,60,640x304` in the quarter
- [x] 3.4 Dragging out of a snap or maximise at 3 px, placed under the pointer once the client commits its own size, and `EQUANTICOS_WINDOW_UNSNAPPED` once the window shows floating. Verify: the window back at `320,180,640x400`; the double-click on the maximised bar still restores it

## 4. Documentation and the rest

- [x] 4.1 Every image this change reaches passes `./eqos test`: desktop
- [x] 4.2 README, and the wiki in all five languages (Graphics, Testing, Images, Changelog, Roadmap), on the wiki branch `feat/windows-snap-to-the-screen-edges`
