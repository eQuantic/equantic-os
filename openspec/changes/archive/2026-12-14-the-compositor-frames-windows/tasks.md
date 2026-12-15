# Tasks

## 1. forge drags and double-clicks

- [x] 1.1 A display step accepts `drag_to` and `clicks`, and sends a press, motion in steps and a release, or the clicks. Verify: forge's unit tests parse both; the desktop test's drag moves the GL window
- [x] 1.2 libinput treats QEMU's virtio tablet as virtual, so its buttons are not debounced. Verify both ways: without the quirk the compositor sees one press of the test's double-click and the boot fails with `maximise=none`; with it, the window is restored

## 2. The frame's picture

- [x] 2.1 The text module draws a string into pixels, and cuts it to a width with an ellipsis. Verify: unit tests for the cut
- [x] 2.2 The bar's picture: background, corners, edge, controls in their states, glyphs and title, by coverage. Verify: unit tests read the bar's pixels (control colours active and inactive, a pressed control dimmed, square corners when maximised)

## 3. The compositor frames windows

- [x] 3.1 xdg-decoration, preferring server-side; a window is framed by its committed mode. Verify: the probes report `decoration=server`; a client that never asks gets no frame (unit test of the decision)
- [x] 3.2 Frames drawn and hit in stacking order, the edge around the content, placement of the framed window. Verify: the bars' reference pictures; the existing window and pointer checks at the new places
- [x] 3.3 Move grab, control press, double-click, close, maximise and restore, minimise disabled, focus and `activated`. Verify: the desktop test's drag, close, maximise and restore steps
- [x] 3.4 The compositor reports MOVED, MAXIMISED, RESTORED and UNMAPPED when the screen shows them. Verify: the desktop test waits for each

## 4. Clients and the test

- [x] 4.1 The probes ask for server-side decorations, exit on close, and the software probe redraws at a configured size. Verify: `boot-check` reports `close=received maximise=restored`, which the image's `pass` requires
- [x] 4.2 The desktop test's steps and reference pictures. Verify both ways: `./eqos test desktop` passes; with the maximise ignored, the test fails waiting for `EQUANTICOS_WINDOW_MAXIMISED`, and with another title colour the bars' reference pictures fail

## 5. Documentation and the rest

- [x] 5.1 Every image's `./eqos test` passes: minimal, base, desktop, disk
- [x] 5.2 README and the wiki in all five languages (Graphics, Images, Testing, Changelog, Roadmap), on the wiki branch `feat/the-compositor-frames-windows`
