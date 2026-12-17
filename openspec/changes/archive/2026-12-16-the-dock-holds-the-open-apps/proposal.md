# Proposal

Closes #61, a User Story under #6 (The shell: eQuantic Glass in the compositor), itself under #2
(The desktop).

## Why

The desktop has windows with frames and a top bar, and nothing on the screen lists what is open. A
window hidden behind others can only be found by moving the ones in front, and the titlebar's
minimise control has been drawn as a disabled outline because a minimised window had nowhere to come
back from. The design canvas's app bar (board 07) pairs the top bar with a dock: the next surface of
the shell, and the one the launcher (board 11) opens from.

## What Changes

- **The compositor draws a dock**, above every window: a bar 72 px tall with corners of 24, centred
  14 px above the bottom of the screen, with 52 px tiles (corners of 14) 10 px in from its ends and
  10 px apart. Until the glass comes it is solid `#232838` inside the glass's 1 px edge, as the top
  bar is solid.
- **The dock holds the open apps**: one tile per app, the windows grouped by app_id, in the order the
  apps opened, with a 4 px dot 8 px under each tile because the app is running. An app leaves when its
  last window closes; a window that names no app gets a tile of its own. No app ships an icon yet, so
  a tile shows the first letter of the app's name, on one of the board's tile colours chosen by the
  app_id. The name is the app's desktop entry's `Name`, or else its window's title, as the top bar
  already names it.
- **The pointer**: the tile under it rises 6 px and its name shows above it in a label. A press
  compresses the tile, and a release over it brings the app's front window forward with the keyboard:
  its window highest in the stack, or, when every one is minimised, the one minimised last.
- **Minimise works.** The titlebar's minimise control is enabled and amber on the active window: it
  takes the window off the screen and leaves its app's tile in the dock to bring it back. A client's
  own `xdg_toplevel.set_minimized` does the same. The keyboard goes to the window then on top.
- **The compositor offers only what it does**: maximise and minimise, through xdg-shell's
  `wm_capabilities`, no longer full screen and a window menu, which it does not do yet.
- **The dock reserves its height.** The work area ends 14 px above the dock, as board 09 draws a
  maximised window: new windows are centred between the top bar and y = 700 on the test's 1280 × 800
  screen, and maximise fills `0,60,1280x640` there.
- **The test reads the dock.** The compositor reports `EQUANTICOS_DOCK apps="..."` when the dock's
  apps change, and `EQUANTICOS_WINDOW_MINIMISED` and `EQUANTICOS_WINDOW_UNMINIMISED` with the window's
  geometry. The desktop test holds the dock, its raised tile and label, and the dock of a minimised
  app to reference pictures, switches between two apps from the dock, minimises the software window
  and brings it back from its tile, and reads every earlier step 50 px higher, in the smaller work
  area.

Parts reached:

- the compositor (`desktop/compositor`): the dock, the work area, minimise, and app names moved out
  of the top bar into `apps.rs`, which both use;
- eqos-chrome (`desktop/chrome`): the dock's and the label's pictures, and the titlebar's minimise
  control drawn enabled;
- the `eqos-desktop` and `eqos-probes` recipes, which install desktop entries for the software and
  dma-buf probes (`Software Probe`, `DMA-BUF Probe`) beside the GL probe's;
- the desktop image's test and its reference pictures.

No source is added.

## Capabilities

- `dock` (new): what the dock shows, what its tiles do, how a window is minimised to it, and the room
  it reserves.
- `top-bar` (modified): the work area is the screen less the top bar and the dock's reserve.
- `window-frames` (modified): minimise is enabled; maximise fills the smaller work area.
