# Proposal

Closes #46, a User Story under #6 (The shell: eQuantic Glass in the compositor), itself under #2
(The desktop).

## Why

A framed window has rounded top corners on its bar and square ones below, and nothing sets it off
the desktop or the window under it but a 1 px edge. The design canvas gives every window one shape,
the corners of its bar all the way round, and an elevation: e1 for a window that is not active, e2
for the active one (Foundations, "Elevation and motion"). Depth is how the eye tells which window
is in front before it reads a title, and the corners are half drawn.

## What Changes

- **A framed window's corners are all rounded**, to the compact bar's 12 px (the Titlebar board's
  "Compact 32"): the bar's top ones as before, and now the bottom ones. The client's content is cut
  to the curve, concentric with the outside (11 px inside the 1 px edge), and the edge follows it.
- **A framed window casts a shadow**: e2, `0 40 90` black at 55 %, when it is active, and e1,
  `0 18 40` black at 35 %, when it is not. As a CSS box-shadow, it is seen only outside the window's
  shape, so a translucent bar shows the desktop through it, not the shadow.
- **A maximised window meets the screen**, as the Maximise board says: square corners, no cut and no
  shadow.
- **The shape is the target.** A press in a corner cut away reaches the window or the desktop under
  it, and a window's popups are hit before its bar.
- **The test reads both.** The desktop test reads a window's cut corners, top and bottom, the
  content just inside the curve, a maximised window's square corners, and the shadow beside, under
  and around a window, active and not, at the values eqos-chrome's model of the shadow gives. A
  corner with its edge and shadow is held to a reference picture.

Parts reached:

- the compositor (`desktop/compositor`): three shaders (the shadow, the edge, the cut of a client's
  surfaces), the frame's shape, the hit test;
- eqos-chrome (`desktop/chrome`): the elevation tokens and the model of a rounded rectangle's
  Gaussian shadow the shader is held to; the bar's radius made public;
- the desktop image's test and its reference pictures;
- forge's screen steps: a check still failing when the guest powers off says which pixels were
  wrong, where it said only that QMP's socket was gone. The last step reads the screen while
  `boot-check` ends the boot, so a wrong shadow there failed with the socket's error alone.

No source is added.

## Capabilities

- `window-frames` (modified): a framed window's rounded corners, its shadow, and its shape as the
  target of the pointer.
