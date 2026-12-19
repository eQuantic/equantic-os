## MODIFIED Requirements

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
