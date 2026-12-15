# Design

## Prior art

Read on 2026-12-15, from `docs/PRIOR-ART.md`'s compositor and shell area, in each project's source.

- **Upstream (Smithay)** gives the protocol: `XdgShellHandler::resize_request` with the edges a client
  names, the toplevel's `resizing` state, and the client's minimum and maximum size in
  `SurfaceCachedState` (0 for none). Its example compositor, anvil, resizes in a pointer grab
  (`anvil/src/shell/grabs.rs`): the delta from the press, negated for the left and top sides, added to
  the size at the press, clamped to the client's limits, and sent with the `resizing` state on every
  motion; the commit handler (`handle_toplevel_commit`) keeps the opposite side in place, absolutely,
  from the size the client committed. anvil re-anchors only while the drag is on, so a left or top
  commit that arrives after the release is not anchored; its server-side frame has no resize zones.
- **Fedora** ships GNOME. **Mutter** offers xdg-decoration to no one, so a Wayland window's resize
  zones are its client's: **GTK 4** (and libadwaita, which subclasses it) puts 12 px bands outside the
  window and 24 px corners (`gtk/gtkwindow.c`, `RESIZE_HANDLE_SIZE`, `get_edge_for_coordinates`), and
  none when maximised or tiled. Mutter's own drag (`src/compositor/meta-window-drag.c`,
  `calculate_window_size`, `update_resize`) applies size hints and edge resistance, folds motion into
  one update per frame (`queue_update_resize`), and anchors by a gravity taken from the grab
  (`meta_resize_gravity_from_grab_op`); `constraints.c` keeps the titlebar on screen and never above
  the top.
- **KDE**: KWin's zone is the decoration's visible border plus Breeze's resize-only border, about
  10–12 px outside by default and nothing inside; corners reach twice as far along each side
  (KDecoration `updateSectionUnderMouse`). It keeps the grab point at the same fraction of the window,
  re-anchors with a gravity on commit (`Gravity::apply`), batches configures with a zero-delay timer,
  and makes a decorated window no smaller than 150×20 (`XdgToplevelWindow::minSize`).
- **COSMIC** (cosmic-comp, on Smithay): 10 px all outside the window, corners only the squares
  outside both sides; a floor of 360×240 when the client sets none; one size outstanding at a time
  (`latest_size_committed`); and the anchor kept while waiting for the client's last commit
  (`apply_resize_to_location`).
- **niri**: applies motion once per pointer frame, sends no new size while the client has not
  committed the last one (`configure_intent`, citing 1000 Hz mice), and anchors on each commit.
- **Sway**: floating windows resize from their borders or with a modifier; it has no frame bands of
  the canvas's kind.
- **Debian** and **Ubuntu** take GNOME's and KDE's as they are.
- **macOS** does not document its zones; a measurement of macOS 26 found a 19×19 px corner target,
  about three quarters of it outside the window (Norbert Heger, January 2026).

**What eQuanticOS does, and why:**

- **The canvas's bands, 6 px out and 2 px in, with 16 px corners.** GTK, KWin and COSMIC put the whole
  zone outside; the 2 px inside let a window at the screen's edge still be resized, where there is no
  outside. The corners' L wins where the sides meet, as GTK's and KDE's longer corners do, because the
  corner is the most used grip; the 12 px cut of a rounded corner lies inside it, so a press there is
  a resize rather than a click through.
- **Server-side, in the compositor's own hit test**, as KWin and COSMIC do: our frames are drawn by
  the compositor, and a band reaching over another window must be the top window's, which only the
  compositor knows.
- **Smithay's protocol and the `resizing` state**, with the anchor applied on commit from the size the
  client committed, as anvil, COSMIC and niri do: the screen never shows a size the client has not
  drawn. The anchor holds until the client lets the `resizing` state go, which closes the gap anvil
  leaves.
- **One configure per batch of input**, as Mutter does per frame and niri per pointer frame: sizes
  go out after the batch is dispatched, not on every motion event.
- **A floor of 160×80**, between KWin's 150×20 and COSMIC's 360×240: room for the bar's three controls
  and a title, and a strip of content below it.
- **The bar stays below the top bar**, as Mutter's constraints keep a titlebar from going above the
  top: dragging the top side stops there.

## The grips

`eqos-chrome`'s `grip` module holds the geometry, tested on the build machine: `at` finds the grip at a
point around a frame, and `Edges::area` gives a grip's own rectangle, where the pointer finds it and
where it lights up. The compositor asks it before a window's shape, after its popups.

The light is the frame's ring shader, a 2 px ring over the frame's edge and the pixel outside it,
drawn only within the grip's area, so a side lights straight and a corner along its curve. The
pointers are pictures drawn by `eqos-chrome`'s `pointer` module: the arrow ↔ turned for each way, white
with a dark edge like the arrow pointer, its hotspot at its centre.

## The drag

A press on a grip raises the window, gives it the keyboard, and starts the `Resize` grab with the
window's content rectangle at the press. Each motion sets the pending size; after the batch, the
compositor sends it with the `resizing` state. Each commit lays the window out: the sides not dragged
stay where they were, from the committed size. The release sends the state without `resizing`; the
window stays in the resizing table until a commit without it arrives, and its geometry is reported
once (`EQUANTICOS_WINDOW_RESIZED`), as a move's is.

## Risks

- **A client slower than the pointer** gets the latest size only: intermediate sizes are skipped,
  which is the point.
- **Snapping, magnetic edges, the shared edge and touch** (corner handles on a long press) are the
  next slice; until then a resized window can be dragged anywhere a moved one can.
