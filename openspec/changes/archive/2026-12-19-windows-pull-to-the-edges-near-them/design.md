# Design

## Prior art

Read on 2026-12-19, from `docs/PRIOR-ART.md`'s compositor and shell area, through each project's
source. The GNOME files were read through GitLab's API, since its web pages refuse scripts.

- **Upstream (Smithay)** has nothing for a move but `Space`'s positions. The pull belongs to the
  compositor's drag, which is already ours (`State::drag_moved`).
- **Fedora** ships GNOME as GNOME makes it. **Mutter**'s `apply_edge_resistance`
  ([`edge-resistance.c`](https://gitlab.gnome.org/GNOME/mutter/-/blob/main/src/compositor/edge-resistance.c))
  works like this:
  - **Resistance, not a pull.** A side moving towards an edge stops there until it is pushed 32 px
    past a screen or monitor edge, or 16 px past a window's. Moving away, nothing holds it, and only
    edges between the old and new place count.
  - **Which edges.** Screen edges less the struts, monitor edges, and other windows' frame sides on
    the workspace, clipped and less what higher windows cover. An edge counts only when it lines up
    with the window's span on the other axis (`meta_rectangle_edge_aligns`).
  - **Modifiers.** During a mouse drag, other windows resist only with Ctrl held
    (`META_EDGE_RESISTANCE_WINDOWS`). Shift snaps each side to the nearest aligned edge and turns the
    edge tiling off.
  - **No guide.** Nothing is drawn but the tile preview.
  - **No setting.** The thresholds are hard-coded, with no setting in the Mutter or window-manager
    schemas.
- **Debian** and **Ubuntu** ship Mutter as GNOME makes it. Ubuntu's one patch constrains tiled
  windows' edges for Tiling Assistant
  ([patch series](https://salsa.debian.org/gnome-team/mutter/-/raw/ubuntu/latest/debian/patches/series)).
  Tiling Assistant
  ([`moveHandler.js`](https://github.com/Leleat/Tiling-Assistant/blob/main/tiling-assistant@leleat-on-github/src/extension/moveHandler.js))
  adds no magnetism. Its Ctrl and Alt pick other tiling modes.
- **KWin** (`Workspace::adjustWindowPosition` in
  [`workspace.cpp`](https://invent.kde.org/plasma/kwin/-/blob/master/src/workspace.cpp), defaults in
  [`kwin.kcfg`](https://invent.kde.org/plasma/kwin/-/blob/master/src/kwin.kcfg)):
  - **The pull.** It pulls within 10 px, both to the work area's sides (`BorderSnapZone`) and to
    other windows' sides (`WindowSnapZone`).
  - **Which windows.** A window counts only when its span overlaps or touches the moved one's.
    Only facing sides snap, my left to your right, and aligning same-side edges happens only once
    the windows already touch on the other axis. The nearest candidate wins.
  - **No modifier** turns the pull off, and it draws no guide.
- **COSMIC** (`MoveGrab::update_location` in
  [`moving.rs`](https://github.com/pop-os/cosmic-comp/blob/master/src/shell/grabs/moving.rs)) pulls a
  floating window to the output's edges only, never to other windows. It is off by default
  (`edge_snap_threshold` 0), and a setting turns it on at 10 px
  ([`window_management.rs`](https://github.com/pop-os/cosmic-settings/blob/master/cosmic-settings/src/pages/desktop/window_management.rs)).
  No modifier changes it, and it draws no guide.
- **Hyprland** snaps floating windows to each other and to the monitor's edges at 10 px. It is off by
  default and draws nothing
  ([`LayoutManager.cpp`](https://github.com/hyprwm/Hyprland/blob/main/src/layout/LayoutManager.cpp)).
- **macOS**, the quality bar, documents no alignment to other windows. Its Option key during a drag
  tiles faster
  ([Tile app windows](https://support.apple.com/guide/mac-help/tile-app-windows-mchlef287e5d/mac)).
  **Windows** documents no magnetism either; PowerToys' FancyZones shows its zones only while Shift is
  held ([FancyZones](https://learn.microsoft.com/en-us/windows/powertoys/fancyzones)).

**What eQuanticOS does, and why:**

- **A pull, as KWin and COSMIC have, not Mutter's resistance.** Board 10 says "Gestalt alignment
  without pixel hunting". Resistance only stops a side on its way past an edge, so a window dropped
  4 px short stays 4 px short. A pull lands it on the line.
- **8 px, to the work area and to other windows, always on.** The board's number, a little under
  KWin's 10 and Hyprland's 10. GNOME holds other windows' edges only with Ctrl, and COSMIC ships the
  pull off. Here it is on, because the guide says what it does, and Alt lets go.
- **Same-side and facing sides both**, as the board's `linesFor` takes both sides of each window.
  Lining up a column of windows needs the same-side ones, and a window placed beside another needs
  the facing ones.
- **"Level" includes 40 px across**, the board's number. KWin wants overlapping or touching spans,
  so two windows a few pixels apart vertically do not line up their sides. The board's 40 px lets
  them.
- **A guide**, which none of the peers draw, from the board's feedforward: the line a side took is
  shown, so a pull is never a surprise.
- **Alt drags freely**, the board's expert override, turning off both the pull and the snap targets.
  The peers put other meanings on modifiers during a drag: GNOME's Ctrl and Shift add behaviour,
  Tiling Assistant's Alt picks a layout, and macOS's Option tiles faster. The board chose one key that
  only takes behaviour away, so that holding it never leaves a mode behind.

## 1. The pull

`eqos-chrome`'s `snap::pull` holds the rule, so the build machine's tests can read it.

- **Inputs.** The dragged window's frame (its shape's rectangle: the bar, the edge and the content),
  the work area, and the frames of the other placed windows that are not maximised.
- **Order.** Across first: the vertical lines are the work area's left and right sides, and the left
  and right sides of every other window whose span down overlaps the dragged one's, or comes within
  40 px of it. Then down, with the window at its new place across: the horizontal lines are the work
  area's top and bottom, and the tops and bottoms of the windows level with it across.
- **Each axis.** The near side and the far side each take their nearest line within 8 px. The nearer
  of the two pulls wins, the near side on a tie, and the window moves so that side lies on its line,
  keeping its size.

The compositor pulls only while no snap target is under the pointer, as board 10 does. A window
waiting to come out of a snap does not move, so it is not pulled either. The window's place is then
kept as before: its bar never above the top bar.

## 2. The guide

Each line taken is shown while the drag lasts:

- **Look.** A vertical guide runs down the work area and a horizontal one across it, 1 px of
  accent-300 with a glow. The glow is CSS's `box-shadow: 0 0 6px`: a Gaussian of sigma 3, 13 % at
  1 px, out to 9 px.
- **Place.** A guide goes on the pulled side's own outermost pixel: a left or top side's line is its
  first pixel, and a right or bottom side's line is one past its last, so that guide goes one pixel
  in, where it stays on the screen at the screen's right edge. The guides are drawn above every window
  and under the top bar and the dock, as the board's z-index puts them.
- **Pictures.** Two pictures are made once for the work area, vertical and across, and placed at the
  line.

The compositor reports `EQUANTICOS_GUIDES x=<x|none> y=<y|none>` when a frame shows guides that
changed. The guides go away when the button comes up.

## 3. Alt

Each motion of a drag reads the keyboard's modifiers. With Alt held, there is no snap target and no
pull, and the window follows the pointer exactly. A target that was armed disarms on that motion, as
on the board, where the drag reads `altKey` on each move.

## 4. What the test reads

**forge.** forge's display steps learn `keys`: QEMU's names of keys held through the step's drag or
click.

- **Timing.** They go down 600 ms before it and come up 600 ms after it. The keyboard and the tablet
  are two devices, and a compositor that reads input late takes each device's queued events in turn.
  The first run of this test showed it: the compositor saw Alt pressed and released after the whole
  drag, sent 200 ms after the key. With the lead it saw them in order.
- **Refusals.** forge refuses keys on a step with no drag or click, keys on a held drag, and a name
  that is not lower case, digits and `_`.

**The desktop test**, after the snapping steps and before the minimise:

- it drags the software window to 5 px from the work area's left side and holds it, reading
  `EQUANTICOS_GUIDES x=0 y=none` and the guide's line below the window and below the top bar;
- released, the window is at `1,180`, its frame against the side;
- it drags the window 4 px to the right with Alt held, and it stays at `5,180`;
- it drags the window back to `320,180` for the steps after.

**Proof both ways.** With the pull at 3 px instead of 8, no guide shows and the test stops after
step 25.
