## MODIFIED Requirements

### Requirement: The compositor draws a dock with the open apps

The compositor SHALL draw a dock above every window, centred 14 px above the bottom of the screen: a
bar 72 px tall with corners of 24, Thin glass inside a 1 px edge of 18 % white, holding one 52 px
tile with corners of 14 per app with a placed window, 10 px from the dock's ends and from each
other, in the order the apps opened. Windows SHALL be grouped by app_id, and a window without one
SHALL get a tile of its own. A tile SHALL show the first letter of the app's name, the `Name` of its
desktop entry or else its window's title, on a colour chosen by its app_id, and a 4 px dot 8 px
under it while the app runs. An app SHALL leave the dock when its last window closes, and with no
app open the dock SHALL not be drawn. The compositor SHALL report the apps the dock shows.

#### Scenario: Three apps in the dock

- **WHEN** the desktop image boots in a test boot and its three probe clients have opened
- **THEN** the compositor reports `EQUANTICOS_DOCK apps="Software Probe, DMA-BUF Probe, GL Probe"`
- **AND** the dock matches its committed reference picture, with a running dot under each tile

#### Scenario: The dock changes

- **WHEN** the compositor draws the dock with another size, colour, order, letter or dot
- **THEN** the screen step holding it to its reference picture fails
