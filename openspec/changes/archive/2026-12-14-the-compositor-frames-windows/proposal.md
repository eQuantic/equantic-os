# Proposal

Closes #37, a User Story under #6 (The shell: eQuantic Glass in the compositor), itself under #2
(The desktop).

## Why

A window on the eQuanticOS desktop today is a bare rectangle centred on the screen. It has no title,
it cannot be moved, and nothing but the client itself can close it. The design canvas has drawn the
window chrome since its first version (boards 02 and 03, decisions D1 to D5 and D8): a compact
titlebar with the window's title and three controls. It is the first part of the shell every window
needs.

## What Changes

- **A window can ask for a frame**, through the xdg-decoration protocol, and the compositor prefers
  to draw it. A client that does not ask draws its own, as the protocol says.
- **The frame is the compact titlebar of the design:**
  - 32 px tall, with its top corners rounded to 12, and a 1 px edge around the window;
  - the title in Inter 13/600, centred on the window and cut with an ellipsis;
  - on the left, close, minimise and maximise: 14 px squares with r 4, 24 px apart, each with a
    24 × 24 target. They are red, amber and green on the active window and neutral on the others,
    and their glyphs show while the pointer is over the cluster.
- **The bar works:**
  - dragging it moves the window;
  - a double-click maximises the window or restores it;
  - close asks the client to close;
  - maximise fills the work area (the screen, until there is a top bar), and a second press
    restores the window's size and place;
  - a press dims a control, the action fires on release over it, and moving off cancels it.
  - Minimise is drawn disabled, as the design draws a control a window cannot use, until the dock
    exists for a minimised window to come back from.
- **Focus follows the windows:** the active window is the one with the keyboard, and it is told
  so (xdg-shell's `activated`). When it closes, the window on top takes the keyboard.
- **The desktop test drives the frame on the screen:**
  - it reads the bars back against committed references, active and inactive;
  - it drags the GL window by its bar;
  - it closes the dma-buf window through its close control;
  - it maximises the software window, then restores it with a double-click.
  - The compositor reports each of these when the screen shows it: `EQUANTICOS_WINDOW_MOVED`,
    `_MAXIMISED`, `_RESTORED` and `_UNMAPPED`. `EQUANTICOS_WINDOW_MAPPED` now ends with
    `decoration=server` or `decoration=client`.
- **forge's display steps can drag and double-click**: `drag_to` presses the left button at the
  pointer, moves it in steps and releases it, and `clicks = 2` clicks twice.
- **QEMU's virtio tablet is a virtual device to libinput**, as spice's tablet already is, so its
  buttons are not debounced. Debouncing a button that cannot bounce lost the second click of every
  double-click the test sent, whenever the compositor read the events late.

Parts reached:

- the compositor (`desktop/compositor`): decorations, the frame's picture, hit testing, pointer
  grabs, focus and the window state;
- the three probe clients, which ask for a frame, close when asked, and the software one, which
  redraws at the size it is given;
- `boot-check`, which reports the close and the restore;
- the `libinput` recipe, which installs one quirk of ours;
- the desktop image's test and its reference pictures;
- forge (`image.rs` and `display.rs`).

No source is added: the C probes generate the xdg-decoration protocol from the `wayland-protocols`
package already built, and the Rust ones take it from the `wayland-protocols` crate already locked.
The kernel, the base images and the update path do not change.

## Capabilities

- `window-frames` (new): how the compositor frames a window, and what the frame's titlebar and
  controls do.
