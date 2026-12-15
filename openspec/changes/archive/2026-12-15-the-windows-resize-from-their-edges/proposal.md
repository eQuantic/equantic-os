# Proposal

Closes #56, a User Story under #6 (The shell: eQuantic Glass in the compositor), itself under #2
(The desktop).

## Why

A window can be moved, maximised and restored, and nothing else changes its size: a window opens at
the size its client chose and keeps it. The design canvas's board 10 (Window edges and snapping)
gives every framed window grips on its sides and corners. This is that board's first half; snapping,
magnetic edges and snap assist are the next slice.

## What Changes

- **Grips around a framed window.** Each side has an 8 px band, 6 px outside the frame and 2 px
  inside it; each corner a 16 px L, which wins over the sides where they meet. A grip belongs to the
  window it frames, above whatever is under it. A maximised window has none.
- **The pointer shows them.** Over a side the pointer is a ↔ or ↕ double-headed arrow, over a corner
  a diagonal one, drawn by `eqos-chrome` like the arrow; and the grip under the pointer lights up as a
  2 px accent-300 line along the frame, following its rounded corners.
- **A drag resizes the window.** The size follows the pointer through xdg-shell's configure with the
  `resizing` state; the side across from the one dragged stays where it was, the window moved only
  when its client commits each size. The size stays within the client's minimum and maximum and the
  compositor's floor (160x80, room for the bar's controls), and dragging the top never puts the bar
  under the top bar. A client that draws its own frame may start the same drag
  (`xdg_toplevel.resize`).
- **The compositor reports** `EQUANTICOS_WINDOW_RESIZED` once the drag ends.
- **A cut corner is the corner's grip.** The 12 px corner cut away lies inside the corner's L, so a
  press there starts a resize instead of reaching what is under the window.
- **The test resizes a window.** The desktop test reads the lit side and the ↔ pointer, drags the
  software window's right side out and back and its top-left corner out and back, and reads the
  geometry and the content after each.

Parts reached:

- the compositor (`desktop/compositor`): the grips in the hit test, the resize grab, the layout of a
  window being resized, the grip's light and the resize pointers;
- eqos-chrome (`desktop/chrome`): the grips' geometry and the resize pointers' pictures, tested on the
  build machine;
- the desktop image's test.

No source is added.

## Capabilities

- `window-frames` (modified): a framed window is resized from its grips, and a cut corner is its
  corner's grip.
