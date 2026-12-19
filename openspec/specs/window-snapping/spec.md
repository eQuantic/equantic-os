# window-snapping Specification

## Purpose
Where a window dragged by its bar snaps at the screen's edges (halves, quarters, maximise), how the
target is armed and previewed, and how a snapped or maximised window is dragged back out.

## Requirements

### Requirement: The pointer chooses a snap target at the screen's edges

While a window is dragged by its bar, the pointer SHALL aim at a target: the top edge (in the top bar,
or within 2 px below it) maximises, the left or right edge (within 2 px) gives that half of the work
area, and a side within 72 px of the work area's top or bottom gives that quarter. Halves and quarters
SHALL tile the work area exactly.

#### Scenario: Every pointer position gives its target

- **WHEN** eqos-chrome's tests place the pointer on the top bar, on each side, near each corner and
  in the middle of a 1280 × 800 screen
- **THEN** they read maximise, the halves, the quarters and no target, and each target's rectangle
  in the work area from y = 28 to y = 700

### Requirement: A target arms after 150 ms and is previewed

A target SHALL arm once the pointer has stayed on it 150 ms, and the compositor SHALL then draw its
preview under the dragged window and above the others: the target's rectangle inset 6 px, corners of
14, accent-300 at 14 % inside a 2 px rim at 80 %. Moving to another target or off every target SHALL
disarm it. The compositor SHALL report `EQUANTICOS_SNAP_PREVIEW target=<target> geometry=<x>,<y>,<w>x<h>`
when a frame shows the preview, with the target's rectangle.

#### Scenario: The left half is previewed

- **WHEN** the test drags the software window to the left edge and holds the button down
- **THEN** the compositor reports `EQUANTICOS_SNAP_PREVIEW target=left geometry=0,28,640x672`, and
  the screen shows the preview's rim and fill in the left half and the right half plain

### Requirement: Releasing on an armed target snaps the window

Releasing the button on an armed target SHALL configure the window with the target's size and the
xdg-shell `tiled` states of the sides of the work area it touches, or with `maximized` at the top
edge, and SHALL move it there when its client commits that size. Releasing before a target arms SHALL
not snap. The compositor SHALL report `EQUANTICOS_WINDOW_SNAPPED app_id=<id> target=<target>
geometry=<x>,<y>,<w>x<h>` when a frame shows the window snapped.

#### Scenario: Snapped to the left half, then to the top-right quarter

- **WHEN** the test releases the software window on the armed left half
- **THEN** the compositor reports `EQUANTICOS_WINDOW_SNAPPED app_id=eqos-probe-client target=left
  geometry=0,60,640x640` and the screen shows the window filling the left half
- **AND** after a drag out to the right edge near the top, held until its preview shows and released,
  the compositor reports the window snapped with `target=top-right geometry=640,60,640x304`

### Requirement: A snapped or maximised window is dragged back out

Dragging a snapped or maximised window's bar 3 px SHALL ask its client for the size it had before,
and once the client commits it, place the window under the pointer with the point of its bar the
pointer held kept in proportion. Resizing a snapped window from its grips SHALL leave it floating at
its new size. The compositor SHALL report `EQUANTICOS_WINDOW_UNSNAPPED app_id=<id> geometry=...` when
a frame shows a window no longer snapped.

#### Scenario: Dragged out of the quarter

- **WHEN** the test drags the snapped software window from the middle of its bar to (640, 164)
- **THEN** the compositor reports `EQUANTICOS_WINDOW_UNSNAPPED app_id=eqos-probe-client
  geometry=320,180,640x400`, the window back at its own size with the middle of its bar under the
  pointer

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
