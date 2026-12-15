# Proposal

Closes #44, a User Story under #6 (The shell: eQuantic Glass in the compositor), itself under #2
(The desktop).

## Why

The desktop has windows with frames, and nothing else on the screen says what is in front or what
time it is. The design canvas's app bar (board 07) starts with the top bar: the system's symbol, the
active app's name and the clock. It is the next surface of the shell, and the one every other surface
(the system menu, app menus, status icons, the calendar) will hang from.

## What Changes

- **The compositor draws a top bar**, 28 px tall across the top of the screen, above every window:
  - the eQuantic symbol on the left, 22 px in its 28 px corner, where the system menu will open;
  - the active app's name in Inter 13/600: the `Name` of the desktop entry for its app_id, or else
    the window's title;
  - the clock on the right, day, date and time (`Sun 13 Dec 14:32`) in the system's time zone, in
    Inter's tabular numerals, updated as the minute turns and when the system clock is set.
- **The bar reserves its height.** New windows are centred in the work area below it, maximise fills
  that work area, and a window's own bar cannot be dragged under it.
- **Until the glass comes, the bar is solid** `#232838`, the design's own fallback for reduced
  transparency. Blur and the adaptive tint need a shader pass, and come with it.
- **eqos-chrome learns to fill a vector path**, the subset of SVG path data the eQuantic symbol uses,
  and draws the symbol from the canvas's own SVG, kept byte-for-byte equal to it by a test.
- **The test reads the bar.** The compositor reports what the bar shows
  (`EQUANTICOS_TOPBAR app=... clock=...`). The desktop test holds the bar's left part to a reference
  picture, with the GL client's app name taken from a desktop entry the probes now ship. `boot-check`
  holds the clock to the system's own time.

Parts reached:

- the compositor (`desktop/compositor`): the bar, the work area, a clock timer;
- eqos-chrome (`desktop/chrome`): path filling and the bar's picture;
- the `eqos-probes` recipe, which installs a desktop entry for `probe-gl`;
- `boot-check`, which checks the clock;
- the desktop image's test and its reference pictures.

No source is added: the compositor takes `libc`, already locked, for the local time.

## Capabilities

- `top-bar` (new): what the top bar shows and how it holds the work area.
- `window-frames` (modified): maximise fills the work area below the top bar.
