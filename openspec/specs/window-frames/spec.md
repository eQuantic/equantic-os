# window-frames Specification

## Purpose
How the compositor frames a window whose client asks for it, and what the frame's titlebar and its
controls do: move, close, maximise and restore the window, as the eQuantic Glass design draws them.

## Requirements

### Requirement: A window that asks for a frame gets the system's titlebar

The compositor SHALL offer the xdg-decoration protocol and prefer server-side decorations. A window
whose client asks for them, or states no preference on its decoration object, SHALL be framed with
the compact titlebar of the design: 32 px tall, top corners rounded to 12, a 1 px edge around the
window, the title in Inter 13/600 centred on the window and cut with an ellipsis, and close,
minimise and maximise on the left as 14 px squares with r 4 at a 24 px pitch. A window whose client
asks for client-side decorations, or never creates a decoration object, SHALL get no frame.

#### Scenario: The probes' windows are framed

- **WHEN** the desktop image boots in a test boot and its three probe clients ask for server-side
  decorations
- **THEN** the compositor reports each window with `decoration=server`
- **AND** the inactive software window's bar and the active GL window's bar match their committed
  reference pictures

#### Scenario: The bar changes

- **WHEN** the compositor draws the bar with another title, typeface, colour, corner or control
- **THEN** the screen step holding it to its reference picture fails

### Requirement: The bar shows which window is active

The window holding the keyboard SHALL be the active one, and its client SHALL be told through
xdg-shell's `activated` state. Its controls SHALL be red, amber and green; every other window's SHALL
be neutral, with its title at half opacity. When the active window goes away, the window on top SHALL
take the keyboard.

#### Scenario: Two windows, one active

- **WHEN** the GL window opens on top of the software window
- **THEN** the GL window's bar shows coloured controls and the software window's bar shows neutral
  ones

### Requirement: Dragging the bar moves the window

A press on the bar outside the controls and a drag SHALL move the window by the distance the pointer
moved, keeping the bar's top on the screen. A snapped or maximised window SHALL stay until it is
dragged 3 px, and then come back out at its own size; a drag released on an armed snap target SHALL
snap the window there. The compositor SHALL report the new place once the drag ends, in one line.

#### Scenario: The GL window is dragged

- **WHEN** the test presses on the GL window's bar, moves the pointer by (192, 100) and releases it
- **THEN** the compositor reports `EQUANTICOS_WINDOW_MOVED app_id=eqos-probe-gl` with the geometry
  moved by (192, 100)
- **AND** the screen shows the GL window at its new place and the window below where it was

### Requirement: The controls act on release

A press on a control SHALL dim it, and the control SHALL act when the button is released over it. A
release elsewhere SHALL cancel it. Close SHALL ask the client to close. Minimise SHALL take the window
to its app's tile in the dock. Maximise SHALL fill the work area below the bar and, pressed again,
restore the window's size and place.

#### Scenario: A window is closed through its control

- **WHEN** the test clicks the dma-buf window's close control
- **THEN** the client receives the close and exits, and `boot-check` reports `close=received`
- **AND** the compositor reports `EQUANTICOS_WINDOW_UNMAPPED app_id=eqos-probe-dmabuf` and the screen
  shows the software window where the dma-buf window was

#### Scenario: A window is minimised through its control

- **WHEN** the test clicks the software window's minimise control
- **THEN** the compositor reports `EQUANTICOS_WINDOW_MINIMISED app_id=eqos-probe-client`

#### Scenario: A press is dragged off a control

- **WHEN** a control is pressed and the button is released outside its target
- **THEN** the control does not act

### Requirement: A window can be maximised and restored

Maximising SHALL configure the window with the `maximized` state and the size of the work area (the
screen less the top bar and the dock's reserve) less the window's own bar, and move it there on the
commit where the client takes the state on. Restoring SHALL configure the previous size without the
state and move the window back on the matching commit. A double-click on the bar SHALL toggle between
the two, and so SHALL a client's own `set_maximized` and `unset_maximized`, which SHALL first bring a
minimised window back.

#### Scenario: Maximise, then a double-click

- **WHEN** the test clicks the software window's maximise control
- **THEN** the client redraws at the screen's width and the work area's height less its own bar, and
  the compositor reports `EQUANTICOS_WINDOW_MAXIMISED` with geometry `0,60,1280x640`
- **AND** after a double-click on the bar, the compositor reports `EQUANTICOS_WINDOW_RESTORED` with
  the window's previous geometry, and `boot-check` reports `maximise=restored`

### Requirement: A display step can drag and double-click

A `[[test.display]]` step SHALL accept `drag_to`, a point as fractions of the screen: after the
step's check and pointer move, the left button is pressed, the pointer moves to the point in steps,
and the button is released, unless the step has `hold = true`, which keeps it down for a later step
whose `release = true` lets it go after that step's check and pointer move. A step SHALL refuse a
`hold` without a `drag_to`, a `release` with no button held, and a drag or a click while one is held.
It SHALL accept `clicks`, how many times its `click` is sent. It SHALL accept `keys_up` and
`keys_down`, QEMU's names of keys: after the check, the move and a release, the keys in `keys_up` come
up and those in `keys_down` go down, before the step's drag or click, and stay down for a later step's
`keys_up`. It SHALL refuse a `keys_up` for a key that is not down, a `keys_down` for a key already
down, and a name outside lower case, digits and `_`.

#### Scenario: A drag reaches the guest

- **WHEN** a step moves the pointer onto a window's bar and has a `drag_to`
- **THEN** the guest's compositor sees a press, motion to the point and a release, and moves the
  window

#### Scenario: A held drag is read, then released

- **WHEN** a step's drag to the left edge has `hold = true` and the next step waits for the snap
  preview, checks it and has `release = true`
- **THEN** the screen is read while the button is down, and the window snaps on the release

#### Scenario: A drag with a key held

- **WHEN** a step has `keys_down = ["alt"]`, the next one waits for the compositor to report Alt down
  and drags, and the one after has `keys_up = ["alt"]`
- **THEN** the guest sees Alt go down before the press and come up after the release

### Requirement: A framed window has rounded corners

A framed window SHALL have the compact bar's 12 px radius at all four corners of its shape (its bar,
its edge and its content together), measured outside the 1 px edge. The client's surfaces SHALL be
cut to the same shape inside the edge, with an 11 px radius, so that the content, the edge and the
outside share their corners' centres; the edge SHALL follow the curve. A maximised window SHALL have
square corners and SHALL not be cut. A window's popups SHALL never be cut.

#### Scenario: The corners of the software window

- **WHEN** the software window, restored at `320,230,640x400`, is the only window
- **THEN** the pixels at the corners of its shape's rectangle, and the content's own bottom corners,
  show the desktop under the window's shadow
- **AND** the content's pixels just inside the curve, and its top corners under the bar, show the
  client's colour

#### Scenario: A maximised window's corners

- **WHEN** the software window is maximised
- **THEN** the screen's bottom corners show the client's colour

### Requirement: A framed window casts a shadow

A framed window SHALL cast a black shadow straight down, as a CSS box-shadow with the design's
elevation tokens: e2 (offset 40, blur 90, opacity 0.55) when it is active and e1 (offset 18, blur 40,
opacity 0.35) when it is not. The shadow SHALL be the window's rounded shape blurred by a Gaussian
of half the blur as its standard deviation, drawn over three standard deviations, and seen only
outside the window's shape. A maximised window SHALL cast none. The shader SHALL compute the
shadow as eqos-chrome's elevation model does, and the desktop test SHALL read it at that model's
values.

#### Scenario: The shadow beside an inactive and an active window

- **WHEN** the software window is not active and nothing else's shadow reaches 10 px left of it
- **THEN** the pixel there is the desktop dimmed by e1, as the model gives it
- **AND** once it is the only window, and active, the same pixel is dimmed by e2, and the pixel
  29 px below it by e2's shadow there

#### Scenario: No shadow under the bar

- **WHEN** the active window's translucent bar is drawn over the desktop
- **THEN** the bar's pixels show the desktop through the bar, not the shadow

#### Scenario: The shadow changes

- **WHEN** the compositor draws the shadow with another offset, blur, opacity or shape
- **THEN** the desktop test's pixels or its reference picture of a corner fail

### Requirement: A framed window is hit on its shape

The pointer SHALL reach a framed window only on its shape or its grips. A position in a corner cut
away SHALL be that corner's grip: the 12 px cut lies inside the corner's 16 px L, so a press there
resizes the window. A position past the grips and outside the shape SHALL be the window's below, or
the desktop's. A window's popups SHALL be hit before its grips, its bar and its content.

#### Scenario: A press in a cut corner

- **WHEN** the test presses in the software window's top-left corner, outside the curve, and drags
- **THEN** the window is resized by its top-left corner, and the compositor reports the new geometry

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
