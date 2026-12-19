# Design

## Prior art

Read on 2026-12-19, from `docs/PRIOR-ART.md`'s compositor and shell area, through each project's
source. The GNOME files were read through GitLab's API, since its web pages refuse scripts.

- **Upstream (Smithay)** has no snapping. `Space` only maps, raises and unmaps, and anvil does not
  snap. xdg-shell
  ([`xdg-shell.xml`](https://gitlab.freedesktop.org/wayland/wayland-protocols/-/blob/main/stable/xdg-shell/xdg-shell.xml))
  offers `tiled_left`, `tiled_right`, `tiled_top` and `tiled_bottom` since version 2. Each says that
  edge meets another part of the layout, so the client draws no shadow outside its geometry there.
  Unlike `maximized`, they leave the configured size a hint. Smithay keeps the states server-side and
  filters them only when it sends a configure to an older client.
- **Fedora** ships GNOME as GNOME makes it. Its override
  ([`00_org.gnome.shell.gschema.override`](https://gitlab.gnome.org/GNOME/gnome-shell/-/blob/main/data/00_org.gnome.shell.gschema.override))
  turns Mutter's `edge-tiling` on. **Mutter**'s `update_move_maybe_tile`
  ([`meta-window-drag.c`](https://gitlab.gnome.org/GNOME/mutter/-/blob/main/src/compositor/meta-window-drag.c))
  works like this:
  - **Targets.** A pointer within 48 px of the work area's side tiles left or right, and the top bar
    maximises. There are no quarters, and Shift turns tiling off.
  - **Preview.** gnome-shell's `TilePreview`
    ([`windowManager.js`](https://gitlab.gnome.org/GNOME/gnome-shell/-/blob/main/js/ui/windowManager.js))
    sits just below the dragged window, grows from it to the target in 250 ms, and shows as an accent
    fill with a 1 px accent border.
  - **Dragging out.** A tiled or maximised window comes back out once dragged 48 px. Its x keeps the
    pointer at the same fraction of its width.
  - **States.** `fill_states`
    ([`meta-wayland-xdg-shell.c`](https://gitlab.gnome.org/GNOME/mutter/-/blob/main/src/wayland/meta-wayland-xdg-shell.c))
    tells a lone left tile it is tiled left, top and bottom, and adds right only when another window
    tiles beside it. A maximised window gets all four.
- **Debian** ships GNOME's defaults, with halves and maximise only.
- **Ubuntu** adds quarters, top and bottom halves and a snap assist through Tiling Assistant
  ([`moveHandler.js`](https://github.com/Leleat/Tiling-Assistant/blob/main/tiling-assistant@leleat-on-github/src/extension/moveHandler.js)),
  which it has enabled by default since 23.10
  ([ubuntu-meta](https://changelogs.ubuntu.com/changelogs/pool/main/u/ubuntu-meta/ubuntu-meta_1.570.4/changelog)).
  Its edge areas are 15 px
  ([schema, v56](https://github.com/ubuntu/Tiling-Assistant/blob/v56/tiling-assistant@leleat-on-github/schemas/org.gnome.shell.extensions.tiling-assistant.gschema.xml)).
- **KWin**'s quick tiling (`Window::checkQuickTilingMaximizationZones` in
  [`window.cpp`](https://invent.kde.org/plasma/kwin/-/blob/master/src/window.cpp)):
  - **Targets.** It tiles a side within 20 px of it, and a quarter in the side's top or bottom 25 %
    (`electricBorderCornerRatio`). It maximises within 5 px of the top.
  - **Delay.** It waits 250 ms only on an edge shared with another monitor.
  - **Outline.** `Outline` draws a translucent frame that morphs to the target.
  - **Dragging out.** A tiled window's first move restores it. `Window::requestTile` places it with
    the pointer at the same fraction of the restored size.
  - **States.** It tells a tiled client all four `tiled_*` states
    ([`xdgshellwindow.cpp`](https://invent.kde.org/plasma/kwin/-/blob/master/src/xdgshellwindow.cpp)).
- **COSMIC** (`SnappingZone` in
  [`moving.rs`](https://github.com/pop-os/cosmic-comp/blob/master/src/shell/grabs/moving.rs)):
  - **Targets.** Nine of them: maximise, the four halves and the four corners, with bands of 22 to
    38 px.
  - **Timing.** They are checked on every motion, with no delay.
  - **Indicator.** A bordered indicator over a dimmed backdrop.
  - **Dragging out.** At move start a window takes its size back, with x by the pointer's ratio.
- **niri**, a scrolling tiler, has no edge snapping.
- **macOS**, the quality bar, tiles at the left and right edges and the corners, and fills the screen
  at the menu bar. It shows a highlighted area before release and tiles faster with Option held
  ([Tile app windows](https://support.apple.com/guide/mac-help/tile-app-windows-mchlef287e5d/mac),
  [tiling settings](https://support.apple.com/guide/mac-help/change-window-tiling-settings-on-mac-mchl118087b0/mac)).
  **Windows** gives halves at the sides and quarters at the corners, with a translucent overlay
  before release
  ([Snap your windows](https://support.microsoft.com/en-us/windows/snap-your-windows-885a9b1e-a983-a3b1-16cd-c531795e6241)).

**What eQuanticOS does, and why:**

- **The board's targets: halves, quarters and the top edge to maximise.** This is Windows', macOS's,
  KWin's and Ubuntu's set. GNOME upstream has no quarters, and on a laptop screen a quarter is often
  the size a second window needs.
- **The pointer decides, at 2 px from a side.** Every peer measures the pointer, not the window. The
  screen's edge stops the pointer, so a thin band is enough. GNOME's 48 px and KWin's 20 px would
  snap a window dragged near an edge but not to it, and the board's hover intent covers the rest.
- **Quarters in the 72 px nearest the work area's top and bottom**, the board's number. KWin's 25 % of
  the height and COSMIC's quarter-height bands grow with the screen. A fixed band keeps a half easy to
  reach on a tall screen.
- **A 150 ms delay before a target arms.** GNOME and COSMIC arm at once, and KWin waits only between
  monitors. A short delay keeps a fast drag past the edge from snapping by accident, which the board
  wants ("no accidental snaps"). macOS likewise asks for a pause, or Option.
- **The preview sits under the dragged window**, as GNOME's does, and shows exactly where the window
  will go. Its look is the board's glass outline. The morph from the window to the target waits for
  the animation clock, as the dock's motion does.
- **`tiled` states for the sides the target touches**, as Mutter sends a lone tile. KWin and COSMIC
  send all four, which tells a half tile it has a neighbour it does not have. That leaves its shadow
  off a side where nothing meets it.
- **Dragging out at 3 px, the pointer kept at the same fraction of the bar.** The fraction is what
  GNOME, KWin and COSMIC all keep. The 3 px is the board's drag threshold, and GNOME's 48 px makes a
  maximised window feel stuck.

## 1. The targets

`eqos-chrome`'s `snap` module holds the rules, so the build machine's tests can read them. Its
inputs are the pointer, the screen's width, the top bar's height and the work area. Checked in order:

- the pointer at or above the top bar's bottom plus 2 px maximises;
- otherwise, within 2 px of the left or right side:
  - above the work area's top plus 72 px, that side's top quarter;
  - below its bottom minus 72 px, that side's bottom quarter;
  - otherwise, that half;
- anywhere else, no target.

A target's rectangle is the framed window's, its bar included. Halves split the work area's width,
and quarters split its height too, the right and bottom ones taking an odd pixel, so the targets tile
the area exactly. The content goes below the window's own bar, as a maximised window's does.

## 2. The drag

Every drag of a window by its bar is the compositor's `Drag`: from the titlebar, or for a client's
own `xdg_toplevel.move`. It keeps the press point and the pointer's offset from the window's content.

- **A floating window** follows the pointer from the first motion, as before.
- **A snapped or maximised window** stays until the pointer has moved 3 px from the press. Its client
  is then asked for the size it had before, and the window stays where it is until the client commits
  that size. Once it has, the window goes under the pointer:
  - its x keeps the pointer at the fraction of the bar's width it held;
  - its y keeps the pointer's offset from the content;
  - from then on it follows the pointer.

  A double-click on a maximised bar still restores it: the first click's press moves less than 3 px.
- **Aiming.** Each motion asks for the target under the pointer. A new target starts a 150 ms timer
  on the event loop (calloop's `Timer`). A change of target cancels the old timer, and leaving every
  target cancels it too. When the timer fires on the same target, the target arms, and its preview
  picture (`snap::preview`, the target's rectangle inset 6 px) is uploaded once.
- **Release.** Releasing on an armed target snaps the window. Releasing anywhere else drops the aim.

## 3. Snapping

Snapping to the top edge is maximising, as it is today. Snapping to a half or a quarter goes like this:

- **The restore size.** The window's place and size are kept to come back to, unless it is already
  maximised or snapped, in which case it keeps the ones from before.
- **The configure.** The client is sent the target's size with the `tiled` states of the target's
  sides, and with `maximized` unset.
- **The layout.** The window moves to the target when the client commits a tiled state, as maximise
  waits for the client to take `maximized` on. A client that ignores the size, which the tiled states
  allow, is placed at the target's corner at whatever size it drew.

How a snapped window changes:

- **Maximise and restore.** Maximising a snapped window keeps its restore size from before the snap.
  Restoring it, from either state, lets every state go.
- **Resizing.** A snapped window resized from its grips forgets its snap: the first configure of the
  resize lets the tiled states go, and it floats at the size it is given.
- **Corners and shadows.** A snapped window keeps its rounded corners and its shadow, since it is not
  maximised. Whether tiled edges lose them is a choice for the glass.

## 4. What the test reads

**forge.** forge's display steps learn to hold a drag. A step's `drag_to` with `hold = true` leaves
the left button down, and a later step with `release = true` lets it go after its own check and its
pointer move. forge refuses:

- a `hold` without a drag;
- a `release` with nothing held;
- a drag or a click while a button is held.

**The compositor reports:**

- `EQUANTICOS_SNAP_PREVIEW target=<name> geometry=<x>,<y>,<w>x<h>`, with the target's rectangle,
  when a frame shows a preview;
- `EQUANTICOS_WINDOW_SNAPPED app_id=<id> target=<name> geometry=...` when a window is shown
  snapped, or snapped to another target;
- `EQUANTICOS_WINDOW_UNSNAPPED app_id=<id> geometry=...` when it is shown floating again.

**The desktop test**, between the resize steps and the minimise:

- it drags the software window to the left edge, holds it, reads the preview's rim and fill and the
  other half plain, and releases;
- it reads the window filling the left half at `0,60,640x640`;
- it drags the window out of the half to the right edge near the top, holds it, reads the top-right
  quarter's preview, and releases;
- it reads the window in the quarter at `640,60,640x304`;
- it drags the window out from the middle of its bar to (640, 164), and reads it back at its own
  size at `320,180`, where it started, so every later step runs as before.

**eqos-chrome's tests** hold the rest: every target's position and rectangle, and the preview's
picture.
