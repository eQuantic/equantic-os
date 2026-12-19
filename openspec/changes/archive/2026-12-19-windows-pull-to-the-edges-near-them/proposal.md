# Proposal

Closes #69, a User Story under #6 (The shell: eQuantic Glass in the compositor), itself under #2
(The desktop).

## Why

A window can be snapped to a half or a quarter, but lining one up against the side of the screen or
against another window still takes pixel hunting. The design canvas's board 10 (Window edges and
snapping) answers it with magnetic edges and a guide, and gives the expert an override: Alt drags
freely. The snapping slice (#64) left them for this one.

## What Changes

- **Magnetic edges.** While a window is dragged by its bar and no snap target is under the pointer,
  a side of its frame within 8 px of a line is pulled onto it. The lines are the work area's sides
  and the sides of every other window that is level with it, overlapping it or within 40 px across.
  Across first, then down, and of the two sides on one axis the nearer pull wins.
- **The guide.** A side pulled onto a line shows that line: 1 px of accent-300 with a 6 px glow,
  across the work area, above every window and under the top bar and the dock, while the drag lasts.
- **Alt drags freely.** With Alt held, the drag neither pulls nor aims at a snap target.
- **The test can hold keys.** A `[[test.display]]` step's `keys = ["alt"]` holds those keys down
  through its drag or its click. forge refuses keys on a step with neither, or on a held drag, and a
  key name outside QEMU's (lower case, digits and `_`).
- **The compositor reports** `EQUANTICOS_GUIDES x=<x|none> y=<y|none>` when a frame shows guides.

Parts reached:

- eqos-chrome (`desktop/chrome`): the pull and the guide's picture (`snap.rs`);
- the compositor (`desktop/compositor`): the pull during a drag, Alt, the guides;
- forge (`forge/src/display.rs`, `forge/src/image.rs`): `keys`;
- the desktop image's test.

No source is added.

## Capabilities

- `window-snapping` (modified): magnetic edges with their guide, and Alt.
- `window-frames` (modified): a display step can hold keys.
