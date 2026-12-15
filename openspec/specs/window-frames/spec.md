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
moved, keeping the bar's top on the screen. The compositor SHALL report the new place once the drag
ends, in one line.

#### Scenario: The GL window is dragged

- **WHEN** the test presses on the GL window's bar, moves the pointer by (192, 100) and releases it
- **THEN** the compositor reports `EQUANTICOS_WINDOW_MOVED app_id=eqos-probe-gl` with the geometry
  moved by (192, 100)
- **AND** the screen shows the GL window at its new place and the window below where it was

### Requirement: The controls act on release

A press on a control SHALL dim it, and the control SHALL act when the button is released over it. A
release elsewhere SHALL cancel it. Close SHALL ask the client to close. Maximise SHALL fill the work
area below the bar and, pressed again, restore the window's size and place. Minimise SHALL be drawn
disabled and do nothing until there is a dock to come back from.

#### Scenario: A window is closed through its control

- **WHEN** the test clicks the dma-buf window's close control
- **THEN** the client receives the close and exits, and `boot-check` reports `close=received`
- **AND** the compositor reports `EQUANTICOS_WINDOW_UNMAPPED app_id=eqos-probe-dmabuf` and the screen
  shows the software window where the dma-buf window was

#### Scenario: A press is dragged off a control

- **WHEN** a control is pressed and the button is released outside its target
- **THEN** the control does not act

### Requirement: A window can be maximised and restored

Maximising SHALL configure the window with the `maximized` state and the size of the work area (the
screen less the top bar) less the window's own bar, and move it there on the commit where the client
takes the state on. Restoring SHALL configure the previous size without the state and move the window
back on the matching commit. A double-click on the bar SHALL toggle between the two, and so SHALL a
client's own `set_maximized` and `unset_maximized`.

#### Scenario: Maximise, then a double-click

- **WHEN** the test clicks the software window's maximise control
- **THEN** the client redraws at the screen's width and its height less the top bar and its own bar,
  and the compositor reports `EQUANTICOS_WINDOW_MAXIMISED` with geometry `0,60` at that size
- **AND** after a double-click on the bar, the compositor reports `EQUANTICOS_WINDOW_RESTORED` with
  the window's previous geometry, and `boot-check` reports `maximise=restored`

### Requirement: A display step can drag and double-click

A `[[test.display]]` step SHALL accept `drag_to`, a point as fractions of the screen: after the
step's check and pointer move, the left button is pressed, the pointer moves to the point in steps,
and the button is released. It SHALL accept `clicks`, how many times its `click` is sent.

#### Scenario: A drag reaches the guest

- **WHEN** a step moves the pointer onto a window's bar and has a `drag_to`
- **THEN** the guest's compositor sees a press, motion to the point and a release, and moves the
  window
