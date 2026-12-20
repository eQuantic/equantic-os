# Design

## Prior art

Read on 2026-12-19, from Apple's Human Interface Guidelines and then `docs/PRIOR-ART.md`'s
compositor and shell area, through each project's source. The GNOME and KDE files were read through
GitLab's API, since their web pages refuse scripts.

- **Apple** first. The HIG's [Windows](https://developer.apple.com/design/human-interface-guidelines/windows)
  and [Multitasking](https://developer.apple.com/design/human-interface-guidelines/multitasking)
  pages describe resizing windows and the system's tiling controls, but neither an offer for the
  free side nor a shared edge. macOS's windowed tiling documents neither
  ([tiling](https://support.apple.com/guide/mac-help/mac-window-tiling-icons-keyboard-shortcuts-mchl9674d0b0/mac)).
  **Split View** does both, in full screen: once one window takes a side, the other side shows the
  other windows to click, and the separator between the two makes one side bigger and the other
  smaller ([Split View](https://support.apple.com/guide/mac-help/use-apps-in-split-view-mchl4fbe2921/mac)).
- **Upstream (Smithay)** has neither. A `Space` knows where windows are and xdg-shell carries the
  tiled states. Offering windows and pairing two resizes belong to the compositor's own drag and
  resize, which are already ours (`State::drag_released`, `State::resize_to`).
- **Fedora** ships GNOME as GNOME makes it, with edge tiling on (gnome-shell's
  `00_org.gnome.shell.gschema.override`, shipped by Fedora's `gnome-shell.spec`). **Mutter**:
  - **The tile match.** `meta_window_find_tile_match`
    ([`window.c`](https://gitlab.gnome.org/GNOME/mutter/-/blob/main/src/core/window.c)) takes the
    topmost window tiled to the opposite half, on the same monitor and workspace and not minimised.
    It drops it when the two leave a gap or overlap wider than the drag threshold, or when a third
    window shows between them.
  - **The shared edge.** While one of them is resized, `adjust_size_for_tile_match`
    ([`meta-window-drag.c`](https://gitlab.gnome.org/GNOME/mutter/-/blob/main/src/compositor/meta-window-drag.c))
    clamps the width so both keep their minimum width, stores the window's share of the work area
    (`tile_hfraction`), and lays the match out again at the rest, live. Both stay tiled.
  - **No offer.** gnome-shell's `windowManager.js` draws only the tile preview.
- **Debian** and **Ubuntu** ship Mutter as GNOME makes it, and both package **Tiling Assistant**
  ([source](https://github.com/ubuntu/Tiling-Assistant/tree/v56/tiling-assistant@leleat-on-github/src/extension)).
  Ubuntu's package only renames its UUID. Debian's `task-gnome-desktop` does not install it.
  - **The offer.** After any tile but a maximise, `tryOpeningTilingPopup` opens a popup when the
    work area less the tile group is one rectangle of at least 250 by 250. The popup is GNOME's
    Alt+Tab switcher, app icons with thumbnails for apps with several windows, centred on that
    rectangle. The work area is dimmed (black at 180 of 255) with the tiled window above the dim.
  - **Which windows.** Those on the workspace that can move and resize, less the tile group.
  - **Picking and dismissing.** The chosen window fills the rectangle, or half of it with Shift or
    Alt. Escape, Tab or a click outside dismisses the popup.
  - **Tile groups resize together** (`resizeHandler.js`): sides within 5 px of the dragged one
    follow it live, with Ctrl limiting that to windows touching it. Nothing checks the neighbours'
    minimum sizes.
- **KWin**: in Plasma 6.8, dragging a tile's inner side (`Tile::resizeFromGravity`) moves the
  split in `QuickRootTile::relayoutToFit`
  ([`quicktile.cpp`](https://invent.kde.org/plasma/kwin/-/blob/master/src/tiles/quicktile.cpp)), so
  every half and quarter follows, each at least 0.15 of the screen. On master, `Tile::resizeBy`
  ([`tile.cpp`](https://invent.kde.org/plasma/kwin/-/blob/master/src/tiles/tile.cpp)) keeps the
  sibling at least as wide as the larger of 100 px and its windows' minimum. Dragging an outer side
  untiles the window. No offer.
- **COSMIC**: a floating window's resize (`ResizeSurfaceGrab`
  ([`resize.rs`](https://github.com/pop-os/cosmic-comp/blob/master/src/shell/layout/floating/grabs/resize.rs)))
  moves only that window. Its tiling mode moves the split between two siblings, each at least
  360 px. No offer.
- **Windows**, a reference for this board: after a snap, Snap Assist shows the other open windows,
  and the one chosen fills the free side. The windows snapped together form a snap group, and
  resizing their shared border resizes the windows on both sides
  ([Snap your windows](https://support.microsoft.com/en-us/windows/experience/snap-your-windows)).

**What eQuanticOS does, and why:**

- **An offer, as macOS's Split View makes, on the desktop.** Board 10 asks for "Snap Assist on
  drop". Split View offers the other windows for the free side, but only in full screen; Windows
  and Tiling Assistant make the same offer after a snap on the desktop, where eQuanticOS's halves
  live. GNOME, KWin and COSMIC leave the free half empty, and it is the gap the board names.
- **Only after a half, and only into a free one.** A quarter leaves an L of three quarters, not one
  rectangle, which Tiling Assistant's rule refuses too. When the other half, or one of its
  quarters, already holds a snapped window, there is nothing to fill: Windows and Tiling Assistant
  offer only free space.
- **Names and colours, not thumbnails yet.** Split View and Windows show the windows themselves.
  Each pill shows the app's name and the colour of its dock tile, so the card and the dock agree. A name is cut past 320 px, as the dock's label is, and the
  card offers the front windows that fit in the half, 14 in the work area's 672 px, so it never
  leaves its half. Thumbnails need each window's picture scaled down, which a
  later slice of the shell can bring to the card, the dock and the switcher together.
- **A light dim.** #0b1020, the shell's ink, at 35 %, where Tiling Assistant dims with black at
  70 %: the windows behind stay legible, and the choice is among them.
- **Dismissed the ways Tiling Assistant is.** "Not now", Escape, a press outside the card, a new
  drag or resize, or the snapped window leaving its half or closing. Escape is taken from the
  focused window only while the card is open.
- **A shared edge for any two windows whose sides meet**, not only tiles. It is Split View's
  separator, on the desktop. Mutter pairs tiled windows and KWin its tiles, but the magnetic edges of 8h already line floating windows up, and a
  shared edge is what lining them up is for. The sides meet within 2 px, which covers the frames'
  1 px edges, along more than 40 px. The line stops where either window reaches its smallest size,
  Mutter's and KWin master's rule: Tiling Assistant's lack of one lets a neighbour be crushed.
- **Both float at their new sizes**, as a resized snapped window already does (8g). Split View,
  Mutter, KWin and Windows keep the pair together at the new fraction. Keeping it means remembering the pair, its
  fraction and each window's size from before the snap, which is a window group: a later slice.
- **The pair is chosen at the press.** A window that comes to meet the side during the drag does
  not join it, as in Mutter, which also takes the match when the grab starts.

## The test

The dma-buf probe now draws a new buffer at each configure's size (`EQUANTICOS_DMABUF_RESIZED`), so
the desktop test has two windows that can fill the halves. Before the dma-buf window closes, the
test snaps it left, reads the dim and the card against a reference picture, closes the card with
Escape, snaps the window again, picks the software window from the card, snaps that one out and back
with no card, and drags their shared edge 100 px and back. A pixel of the dma-buf window past x=640,
under the software window's shadow, proves the other side followed. With the pairing turned off,
that pixel reads the desktop and the test stops there.

Two changes to the harness came with the longer test:

- **Keys wait for the compositor.** forge's `keys`, held through a step's drag 600 ms ahead, raced
  again: Alt reached the compositor after the drag, the window was pulled back against the side,
  and the test stalled. A step now puts keys down with `keys_down`, the next one waits for the
  compositor's own `EQUANTICOS_MODIFIERS alt=down` before it drags, and a later one lets them go with
  `keys_up`. No sleep is left to guess.
- **boot-check waits three minutes, not one,** for the dma-buf client to exit and for the maximise:
  the screen steps run meanwhile, and the test is now 48 steps long. Each wait ends as soon as what
  it waits for has happened, so a passing boot is no slower.

## Risks

- Minimised windows are not offered: they are out of the space until the dock brings them back.
- The card is board 10's: its pills are 30 px tall, under the 44 px targets the design asks for
  touch. Its density modes bring those to the whole shell at once, the card included.
