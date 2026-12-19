## ADDED Requirements

### Requirement: A dragged window's sides are pulled onto the lines near them

While a window is dragged by its bar and no snap target is under the pointer, each side of its
frame within 8 px of a line SHALL be pulled onto it. The lines SHALL be the work area's sides and the
sides of every other window that is not maximised and is level with it, overlapping it or within
40 px across. The vertical lines SHALL be taken first, then the horizontal ones from the window's new
place, and of a window's two sides on one axis the nearer pull SHALL win, the left or top one on a
tie.

#### Scenario: The pull's rules

- **WHEN** eqos-chrome's tests place a dragged frame 5 px and 9 px from the work area's side, near
  the sides of a level window and of one 41 px below it, and with both of its sides near lines
- **THEN** they read it pulled at 5 px and free at 9 px, pulled by the level window and not by the
  one below, and pulled by its nearer side

#### Scenario: Pulled onto the work area's side

- **WHEN** the test drags the software window to 5 px from the work area's left side and releases it
- **THEN** the compositor reports `EQUANTICOS_WINDOW_MOVED app_id=eqos-probe-client
  geometry=1,180,640x400`, its frame against the side

### Requirement: A pulled side shows its guide

The line a dragged window's side was pulled onto SHALL show as a guide while the drag lasts: 1 px of
accent-300 with a 6 px glow, across the work area, above every window and under the top bar and the
dock. The compositor SHALL report `EQUANTICOS_GUIDES x=<x|none> y=<y|none>` when a frame shows
guides.

#### Scenario: The guide along the left side

- **WHEN** the test holds the software window's drag 5 px from the work area's left side
- **THEN** the compositor reports `EQUANTICOS_GUIDES x=0 y=none` and the screen shows the accent
  line down the left side, below the top bar and below the window

### Requirement: Alt drags freely

With Alt held, a drag SHALL neither pull the window's sides nor aim at a snap target.

#### Scenario: Off the side with Alt held

- **WHEN** the test drags the software window from against the side 4 px to the right with Alt held
- **THEN** the compositor reports it at `5,180`, where the pointer left it, not pulled back
