# Proposal

Closes #73, a User Story under #6 (The shell: eQuantic Glass in the compositor), itself under #2
(The desktop).

## Why

A window snapped to a half leaves the other half empty, and filling it means finding the next window
and dragging it there too. Two windows side by side then have to be resized one at a time, leaving a
gap or an overlap. Board 10 (Window edges and snapping) answers both: snap assist offers the other
windows for the free half, and a shared edge resizes both windows at once. They are the last pieces
of the board.

## What Changes

- **Snap assist.** Once a window dragged to a half shows there, the other half dims (#0b1020 at
  35 %), and a card centred on it offers the other windows, front one first:
  - the title "Fill the other side";
  - one pill per window, its app's name and colour;
  - "Not now".

  Releasing on a pill snaps that window to the free half and brings it forward. "Not now", a press
  anywhere outside the card, a new drag or resize, or the snapped window leaving its half closes the
  card. With no other window, no card opens.
- **The shared edge.** A single side of a window that meets another window's opposite side is a
  shared edge: within 2 px, the frames' 1 px edges included, along more than 40 px. Dragging it
  resizes both: the other window gives up the room the first takes, and the line moves only as far
  as both windows' smallest sizes allow. Both float at their new sizes, as a resized snapped window
  does.
- **The dma-buf probe follows its configure.** It draws a new buffer at the size the compositor asks
  for and prints `EQUANTICOS_DMABUF_RESIZED size=<w>x<h>`, so the test has two windows that can share
  the halves and an edge.
- **The compositor reports** `EQUANTICOS_SNAP_ASSIST side=<left|right> apps="<name>, ..."` when the
  card shows.

Parts reached:

- eqos-chrome (`desktop/chrome`): the card's layout and picture (`assist.rs`);
- the compositor (`desktop/compositor`): the assist, its pills, the shared edge;
- the `eqos-probes` recipe: `probe-dmabuf.c`;
- the desktop image's test and a new reference picture.

No source is added.

## Capabilities

- `window-snapping` (modified): snap assist and the shared edge.
