## MODIFIED Requirements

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
