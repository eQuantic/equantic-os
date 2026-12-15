# Design

## Prior art

Read on 2026-12-15, from `docs/PRIOR-ART.md`'s compositor and shell area, through each project's
source.

- **Upstream (Smithay)** offers no shell surface of its own. It offers layer-shell
  (`src/wayland/shell/wlr_layer`), the protocol through which a panel can be a client that asks for
  an exclusive zone.
- **Fedora** ships GNOME as GNOME makes it. **GNOME Shell** draws its top bar inside the compositor's
  process (`js/ui/panel.js`, over Mutter), and reserves its height as a strut. `layout.js` tracks
  every actor marked `affectsStruts` and, in `_updateRegions`, turns each into a strut on the side of
  the monitor it touches; Mutter subtracts the struts from the work area that placement and maximise
  use. Since GNOME 45 the bar no longer names the active app: `panel.js` has the activities button,
  the clock (`DateMenuButton`) and the status area, and no app button.
- **GNOME's clock** (`GnomeWallClock`, in gnome-desktop's `gnome-wall-clock.c`) formats the time once,
  then schedules its next update for the second the minute turns (`60 - seconds`). The source it
  waits on is a date-time source that also fires when the wall clock is set, and it watches
  `/etc/localtime` to follow a change of time zone.
- **KDE Plasma** and **COSMIC** draw their panels as separate clients through layer-shell
  (`layershellv1window.cpp` in KWin; `cosmic-panel`). **Sway** subtracts each layer surface's
  exclusive zone from the usable area, in `arrange_layers`. COSMIC's clock applet
  (`cosmic-applet-time`) formats with chrono in a configurable time zone.
- **Debian** and **Ubuntu** take GNOME's bar as it is. Ubuntu changes the shell by extension (its
  dock) and theme, not the bar.
- **macOS**, the quality bar, names the active app in bold next to the system menu, then that app's
  menus, with the status items and the clock on the right (the HIG on the menu bar).

**What eQuanticOS does, and why:**

- **It draws the bar in the compositor, as GNOME does.** The maintainer chose this over a layer-shell
  client: the bar's glass (blur, the adaptive tint that samples what is under it) needs what only the
  compositor sees, and there is no client toolkit yet.
- **It reserves the bar's height as GNOME's struts and layer-shell's exclusive zone do.** A window
  is never placed under it, and maximise fills the rest.
- **It names the active app, as macOS does and GNOME no longer does.** The design canvas puts the
  app's menus beside its name, and the name says whose menus they are.
- **The clock updates as GNOME's does**: on the minute, and when the clock is set.

## 1. Where the bar lives

The bar is drawn by the compositor, above every window and below the pointer, across the output's
full width. It is a picture on the CPU, like the frames' bars: eqos-chrome draws it, and it is
redrawn only when what it shows changes (the app's name, the clock, the width).

## 2. The work area

The work area is the output less the bar: `(0, 28)` to the bottom-right corner. Three places use it:

- placement centres a new framed window, its own bar included, in the work area;
- maximise fills the work area below the window's own bar: content at `(0, 28 + 32)`;
- a drag keeps the window's own bar inside the work area (its top at `y >= 28`).

A window without a frame is placed and maximised the same way, without its bar.

## 3. What the bar shows

The bar follows board 07 at 1×:

- the background is solid `#232838` until the glass;
- the ink is `#EEF1F8`;
- the symbol is 22 px tall, its box at `x = 11`, centred on the bar's height;
- the active app's name starts at `x = 50`, in Inter 13/600;
- the clock ends 14 px from the right edge, in Inter 13/400 with the `tnum` feature, so its digits
  keep their width as they change.

**The active app** is the toplevel holding the keyboard. Its name is the `Name` key of the
`[Desktop Entry]` group of `/usr/share/applications/<app_id>.desktop`, when that file exists, or
else the window's title. With no window focused, the place is empty. GNOME Shell's app tracker
matches a window to an app the same way, by its desktop entry, and falls back to the window itself.

**The clock** reads the local time with `localtime_r`, after `tzset`, so a new `/etc/localtime` is
followed at the next minute. It is formatted in English, `%a %-d %b %H:%M`, until locales come with
onboarding (#7). Its timer is a `timerfd` on `CLOCK_REALTIME`, armed for the next whole minute with
`TFD_TIMER_ABSTIME | TFD_TIMER_CANCEL_ON_SET`. It fires as the minute turns, also across a suspend,
and early when the wall clock is set; either way the bar is redrawn and the timer armed again.

## 4. The symbol: SVG path data, filled

The symbol is the canvas's own SVG (`design/canvas/assets/logo-white-symbol.svg`), copied into
`desktop/chrome/assets/`, because the desktop recipe builds `desktop/` alone. A unit test holds the
copy byte-for-byte equal to the canvas's file, so the two cannot drift.

eqos-chrome reads the subset of path data the symbol uses: absolute `M`, `L`, `C` and `Z`, with a
fill colour per path. Anything else fails loudly, so a redrawn symbol that uses more is caught by the
tests rather than drawn wrong. Cubic curves are flattened into lines, and the path is filled with the
nonzero rule, each pixel's coverage taken from 4 × 4 samples. A rasteriser crate (resvg, tiny-skia)
would do the same and more. Two hundred lines of our own, tested on the build machine, keep the
compositor free of a dependency the symbol alone would bring.

## 5. What the test reads

The compositor reports the bar when a frame showing a change is on the screen:
`EQUANTICOS_TOPBAR app="<name>" clock="<text>"`. The desktop test holds the bar's left part (the
symbol and the GL client's name, `GL Probe` from the desktop entry `probe-gl` now ships) to a
reference picture, and reads the bar's background where nothing is drawn. The clock changes with the
time, so no picture can hold it: `boot-check` reads the compositor's last clock from `marks` and
requires it to be the system's time, now or one minute ago (`clock=system`).

Every window step of the test moves below the bar: the windows are centred in the work area, so their
geometries shift down by half the bar's height, and maximise fills `0,60,1280x740`.
