## MODIFIED Requirements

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
