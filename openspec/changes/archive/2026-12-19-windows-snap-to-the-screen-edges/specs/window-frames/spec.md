## MODIFIED Requirements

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

### Requirement: A display step can drag and double-click

A `[[test.display]]` step SHALL accept `drag_to`, a point as fractions of the screen: after the
step's check and pointer move, the left button is pressed, the pointer moves to the point in steps,
and the button is released, unless the step has `hold = true`, which keeps it down for a later step
whose `release = true` lets it go after that step's check and pointer move. A step SHALL refuse a
`hold` without a `drag_to`, a `release` with no button held, and a drag or a click while one is held.
It SHALL accept `clicks`, how many times its `click` is sent.

#### Scenario: A drag reaches the guest

- **WHEN** a step moves the pointer onto a window's bar and has a `drag_to`
- **THEN** the guest's compositor sees a press, motion to the point and a release, and moves the
  window

#### Scenario: A held drag is read, then released

- **WHEN** a step's drag to the left edge has `hold = true` and the next step waits for the snap
  preview, checks it and has `release = true`
- **THEN** the screen is read while the button is down, and the window snaps on the release
