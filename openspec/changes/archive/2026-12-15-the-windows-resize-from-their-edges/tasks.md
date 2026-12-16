# Tasks

## 1. eqos-chrome

- [x] 1.1 The grips: an 8 px band per side (6 out, 2 in), a 16 px L per corner that wins where the sides meet, the sides each moves, its way, and its area. Verify: unit tests on the desktop test's own frame, at every reach and past it
- [x] 1.2 The resize pointers: the double-headed arrow, turned for each way, white with a dark edge. Verify: unit tests read the shaft white and the space beside it empty, for each turn

## 2. The compositor

- [x] 2.1 The grips in the hit test, before the shape and after the popups, none on a maximised window; the grip under the pointer lit by the frame's ring shader and shown by its pointer. Verify: the desktop test reads the accent line and the ↔ pointer at the right side, and the arrow at a maximised window's edge
- [x] 2.2 The resize grab and the layout: the size from the pointer within the limits and the floor, sent once a batch, the sides not dragged anchored on each commit until the client lets `resizing` go, the geometry reported once. Verify: the desktop test's right side out and back and top-left corner out and back, at the geometries the drags give; without the anchor, the corner's step never runs
- [x] 2.3 `xdg_toplevel.resize` from a client, honoured as a move is

## 3. Documentation and the rest

- [x] 3.1 Every image's `./eqos test` passes: minimal, base, desktop, disk
- [x] 3.2 README and the wiki in all five languages (Graphics, Home, Roadmap, Changelog), on the wiki branch `feat/windows-resize-from-their-edges`
