## ADDED Requirements

### Requirement: A framed window is resized from its edges and corners

A framed window that is not maximised SHALL have a grip on each side, an 8 px band 6 px outside its
frame and 2 px inside it, and on each corner, a 16 px L along both sides that wins over the sides
where they meet. A grip SHALL be hit before the window's shape and before anything under it. Over a
grip the pointer SHALL be a double-headed arrow along the way it resizes (↔, ↕, or a diagonal at a
corner), and the grip SHALL light up as a 2 px accent-300 line along the frame.

A press on a grip and a drag SHALL resize the window: the compositor SHALL configure the client with
the `resizing` state and the size the pointer gives, within the client's minimum and maximum and a
floor of 160x80, and with the window's bar below the top bar; the sides not dragged SHALL stay where
they were, the window being moved only when its client commits each size. When the button comes up,
the compositor SHALL configure the client without the `resizing` state and report
`EQUANTICOS_WINDOW_RESIZED` with the window's geometry once. A client's `xdg_toplevel.resize` SHALL
start the same drag when the press it names is the pointer's, on that window.

#### Scenario: The right side is lit, and dragged out and back

- **WHEN** the pointer rests 3 px out of the software window's right side
- **THEN** the screen shows the accent-300 line along that side and the ↔ pointer
- **AND** after a drag of 100 px to the right the compositor reports
  `EQUANTICOS_WINDOW_RESIZED app_id=eqos-probe-client geometry=320,230,740x400` and the screen shows
  the content that wide; after the drag back, `geometry=320,230,640x400`

#### Scenario: The top-left corner moves two sides

- **WHEN** the test drags the software window's top-left corner by (-50, -30)
- **THEN** the compositor reports `geometry=270,200,690x430`: the window grew up and to the left, its
  right and bottom sides where they were
- **AND** after the drag back, `geometry=320,230,640x400`

#### Scenario: A maximised window has no grips

- **WHEN** a window is maximised
- **THEN** a press at its edges reaches its bar or its content, and resizes nothing

## MODIFIED Requirements

### Requirement: A framed window is hit on its shape

The pointer SHALL reach a framed window only on its shape or its grips. A position in a corner cut
away SHALL be that corner's grip: the 12 px cut lies inside the corner's 16 px L, so a press there
resizes the window. A position past the grips and outside the shape SHALL be the window's below, or
the desktop's. A window's popups SHALL be hit before its grips, its bar and its content.

#### Scenario: A press in a cut corner

- **WHEN** the test presses in the software window's top-left corner, outside the curve, and drags
- **THEN** the window is resized by its top-left corner, and the compositor reports the new geometry
