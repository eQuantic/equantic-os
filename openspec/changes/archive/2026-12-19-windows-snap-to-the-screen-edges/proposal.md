# Proposal

Closes #64, a User Story under #6 (The shell: eQuantic Glass in the compositor), itself under #2
(The desktop).

## Why

Windows are dragged and resized from their frames, and nothing helps lay two of them side by side or
fill a quarter: each is placed by hand, pixel by pixel. The design canvas's board 10 (Window edges and
snapping) turns the screen's edges into targets, as every desktop the design samples does. The
resizing slice (#56) left the snapping for this one.

## What Changes

- **A window dragged by its bar snaps at the screen's edges.** The pointer decides, as board 10 says:
  - at the top edge (in the top bar, or within 2 px below it) the window maximises;
  - at the left or right edge (within 2 px), it fills that half of the work area;
  - at a side within 72 px of the work area's top or bottom, it fills that quarter.
- **A target arms after 150 ms**, and a glass outline previews it under the dragged window: the target
  inset 6 px, corners of 14, accent-300 at 14 % inside a 2 px rim at 80 %. Releasing commits; moving
  off first, or releasing before it arms, does not snap.
- **Snapping configures the client** with the target's size and the xdg-shell `tiled` states of the
  sides the target touches (`maximized` at the top), and moves the window there when the client
  commits that size, as maximise does.
- **Dragging out**: a snapped or maximised window dragged 3 px by its bar takes back the size it had
  before, under the pointer, with the point of its bar the pointer held kept in proportion. A snapped
  window resized from its grips floats at its new size.
- **The test can hold a drag**: a `[[test.display]]` step's `drag_to` keeps the button down with
  `hold = true`, and a later step lets it go with `release = true`, so a step can read the screen while
  a drag is held.
- **The compositor reports** `EQUANTICOS_SNAP_PREVIEW target=<target> geometry=...` when the preview
  shows, `EQUANTICOS_WINDOW_SNAPPED app_id=... target=... geometry=...` and
  `EQUANTICOS_WINDOW_UNSNAPPED app_id=... geometry=...`.

Parts reached:

- eqos-chrome (`desktop/chrome`): the targets, their rectangles and the preview's picture
  (`snap.rs`);
- the compositor (`desktop/compositor`): drags, the arming timer, the preview, snapping and dragging
  out;
- forge (`forge/src/display.rs`, `forge/src/image.rs`): `hold` and `release`;
- the desktop image's test.

No source is added.

## Capabilities

- `window-snapping` (new): the targets, the preview, snapping and dragging out.
- `window-frames` (modified): a drag of the bar can snap and drag out; a display step can hold a drag.
