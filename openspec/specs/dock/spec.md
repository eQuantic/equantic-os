# dock Specification

## Purpose
What the dock the compositor draws holds (a tile per open app), what its tiles do, how a window is
minimised to it and brought back, and the room it reserves below the work area.

## Requirements

### Requirement: The compositor draws a dock with the open apps

The compositor SHALL draw a dock above every window, centred 14 px above the bottom of the screen: a
bar 72 px tall with corners of 24, solid `#232838` inside a 1 px edge of 18 % white until the glass
comes, holding one 52 px tile with corners of 14 per app with a placed window, 10 px from the dock's
ends and from each other, in the order the apps opened. Windows SHALL be grouped by app_id, and a
window without one SHALL get a tile of its own. A tile SHALL show the first letter of the app's name,
the `Name` of its desktop entry or else its window's title, on a colour chosen by its app_id, and a
4 px dot 8 px under it while the app runs. An app SHALL leave the dock when its last window closes,
and with no app open the dock SHALL not be drawn. The compositor SHALL report the apps the dock shows.

#### Scenario: Three apps in the dock

- **WHEN** the desktop image boots in a test boot and its three probe clients have opened
- **THEN** the compositor reports `EQUANTICOS_DOCK apps="Software Probe, DMA-BUF Probe, GL Probe"`
- **AND** the dock matches its committed reference picture, with a running dot under each tile

#### Scenario: The dock changes

- **WHEN** the compositor draws the dock with another size, colour, order, letter or dot
- **THEN** the screen step holding it to its reference picture fails

### Requirement: A tile brings its app forward

The tile under the pointer SHALL rise 6 px and show the app's name above it in a label. A press with
the left button SHALL compress the tile, and a release over the same tile SHALL raise the app's front
window and give it the keyboard: its window highest in the stack, or, when every one is minimised,
the one minimised last, brought back first. A release elsewhere SHALL cancel the press, and the press
SHALL not move the keyboard.

#### Scenario: The pointer rests on a tile

- **WHEN** the pointer rests on the dma-buf app's tile
- **THEN** the raised tile and its label `DMA-BUF Probe` match their committed reference picture

#### Scenario: Switching apps from the dock

- **WHEN** the test clicks the dma-buf app's tile while the GL window is in front of it
- **THEN** the top bar reports `DMA-BUF Probe` and the screen shows the dma-buf window where the GL
  window was
- **AND** after a click on the GL app's tile, the top bar reports `GL Probe` and the screen shows the
  GL window in front again

### Requirement: A window is minimised to its app's tile

Minimising SHALL take the window off the screen, keep its place, and leave its app's tile in the dock.
The keyboard SHALL go to the window then on top, and the minimised window SHALL be told it is no
longer active. The titlebar's minimise control and a client's `set_minimized` SHALL both minimise.
A click on the app's tile SHALL bring the window back where it was, on top and with the keyboard. The
compositor SHALL report `EQUANTICOS_WINDOW_MINIMISED` and `EQUANTICOS_WINDOW_UNMINIMISED` with the
window's geometry, and SHALL offer only maximise and minimise in xdg-shell's `wm_capabilities`.

#### Scenario: The software window is minimised and brought back

- **WHEN** the test clicks the software window's minimise control
- **THEN** the compositor reports `EQUANTICOS_WINDOW_MINIMISED app_id=eqos-probe-client` with its
  geometry, the screen shows the desktop where the window was, and the dock with its one tile matches
  its committed reference picture
- **AND** after a click on that tile, the compositor reports `EQUANTICOS_WINDOW_UNMINIMISED` with the
  same geometry and the screen shows the window again

### Requirement: The dock reserves its room

The work area SHALL end above the dock's reserve: 14 px below the dock, the dock, and 14 px above it,
whether or not the dock has tiles. New windows SHALL be centred in the work area and maximise SHALL
fill it. The dock SHALL stay above any window dragged over it.

#### Scenario: A maximised window stops above the dock

- **WHEN** the test maximises the software window on a 1280 × 800 screen
- **THEN** the compositor reports `EQUANTICOS_WINDOW_MAXIMISED` with geometry `0,60,1280x640`, and
  the desktop shows below it
