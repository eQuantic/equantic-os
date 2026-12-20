# top-bar Specification

## Purpose
What the top bar the compositor draws shows (the eQuantic symbol, the active app, the clock), and how
it holds the area windows are placed and maximised in.

## Requirements

### Requirement: The compositor draws a top bar

The compositor SHALL draw a bar 28 px tall across the top of the screen, above every window: the
eQuantic symbol on the left, the active app's name in Inter 13/600, and the clock on the right. The
bar SHALL be Regular glass, its ink and symbol following its tint: light ink (`#EEF1F8`) with the
white and lime symbol, or dark ink (`#0E1324`) with the colour symbol.

#### Scenario: The bar is read back from the screen

- **WHEN** the desktop image boots in a test boot and the GL window is active
- **THEN** the bar's left part, the symbol and the name `GL Probe`, matches its committed reference
  picture
- **AND** the bar reads `#1f416c` where nothing is drawn, its glass over the desktop

#### Scenario: The symbol drifts from the design

- **WHEN** either symbol eqos-chrome draws differs from the design canvas's SVG, or uses path data
  the filler does not read
- **THEN** eqos-chrome's tests fail

### Requirement: The bar names the active app

The bar SHALL name the toplevel holding the keyboard: the `Name` of the desktop entry for its app_id
when there is one, else its title, and nothing when no window is focused. The compositor SHALL report
the name it shows.

#### Scenario: A desktop entry names the app

- **WHEN** the GL client, whose app_id has a desktop entry named `GL Probe`, holds the keyboard
- **THEN** the compositor reports `EQUANTICOS_TOPBAR app="GL Probe"`

### Requirement: The clock shows the system's time

The clock SHALL show the day, the date and the time in the system's time zone, in tabular numerals,
and SHALL change as the minute turns and when the system clock is set. The compositor SHALL report
the clock it shows.

#### Scenario: The clock agrees with the system

- **WHEN** the desktop image boots in a test boot
- **THEN** `boot-check` finds the compositor's last clock equal to the system's time, now or a minute
  earlier, and reports `clock=system`

### Requirement: The bar reserves its height

The work area SHALL be the screen less the bar at the top and the dock's reserve at the bottom. New
windows SHALL be centred in it, maximise SHALL fill it, and a window's own bar SHALL NOT be dragged
above it.

#### Scenario: Windows stay below the bar

- **WHEN** the desktop test places, drags, maximises and restores its windows
- **THEN** every reported geometry keeps the window's bar at or below 28 px from the top
