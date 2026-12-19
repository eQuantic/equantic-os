## MODIFIED Requirements

### Requirement: A display step can drag and double-click

A `[[test.display]]` step SHALL accept `drag_to`, a point as fractions of the screen: after the
step's check and pointer move, the left button is pressed, the pointer moves to the point in steps,
and the button is released, unless the step has `hold = true`, which keeps it down for a later step
whose `release = true` lets it go after that step's check and pointer move. A step SHALL refuse a
`hold` without a `drag_to`, a `release` with no button held, and a drag or a click while one is held.
It SHALL accept `clicks`, how many times its `click` is sent, and `keys`, QEMU's names of keys held
down through its drag or its click and released after it, refusing keys on a step with neither, on a
held drag, and a name outside lower case, digits and `_`.

#### Scenario: A drag reaches the guest

- **WHEN** a step moves the pointer onto a window's bar and has a `drag_to`
- **THEN** the guest's compositor sees a press, motion to the point and a release, and moves the
  window

#### Scenario: A held drag is read, then released

- **WHEN** a step's drag to the left edge has `hold = true` and the next step waits for the snap
  preview, checks it and has `release = true`
- **THEN** the screen is read while the button is down, and the window snaps on the release

#### Scenario: A drag with a key held

- **WHEN** a step has a `drag_to` and `keys = ["alt"]`
- **THEN** the guest sees Alt go down before the press and come up after the release
