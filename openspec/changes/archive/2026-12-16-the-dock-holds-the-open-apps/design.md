# Design

## Prior art

Read on 2026-12-16, from `docs/PRIOR-ART.md`'s compositor and shell area, through each project's
source.

- **Upstream (Smithay)** has no dock and no notion of a minimised window. `XdgShellHandler`'s
  `minimize_request` does nothing by default
  ([`src/wayland/shell/xdg/mod.rs`](https://github.com/Smithay/smithay/blob/master/src/wayland/shell/xdg/mod.rs)),
  and `Space` only maps, raises and unmaps
  ([`src/desktop/space/mod.rs`](https://github.com/Smithay/smithay/blob/master/src/desktop/space/mod.rs)).
  `unmap_elem` sends the window `wl_surface.leave`. By default, `XdgShellState::new` offers full
  screen, maximise, minimise and a window menu in `wm_capabilities`. xdg-shell
  ([`xdg-shell.xml`](https://gitlab.freedesktop.org/wayland/wayland-protocols/-/blob/main/stable/xdg-shell/xdg-shell.xml))
  says a client cannot know it is minimised, tells it nothing back, points it to `wl_surface.frame`
  for throttling, and asks it to hide a minimise button the compositor does not offer.
- **A dock as a client** would need a list of windows and a way to act on them.
  [`ext-foreign-toplevel-list-v1`](https://gitlab.freedesktop.org/wayland/wayland-protocols/-/blob/main/staging/ext-foreign-toplevel-list/ext-foreign-toplevel-list-v1.xml),
  which Smithay implements
  ([`foreign_toplevel_list`](https://github.com/Smithay/smithay/blob/master/src/wayland/foreign_toplevel_list/mod.rs)),
  only lists windows: it cannot activate or minimise one. wlroots'
  [`wlr-foreign-toplevel-management`](https://gitlab.freedesktop.org/wlroots/wlr-protocols/-/blob/master/unstable/wlr-foreign-toplevel-management-unstable-v1.xml)
  can, and Smithay does not implement it.
- **Fedora** ships GNOME with no dock
  ([fedora-comps](https://forge.fedoraproject.org/releng/fedora-comps): Workstation's only shell
  extension is the background logo). **GNOME Shell** has the dash, inside the overview, and it
  reserves no room. Its parts:
  - **Order.** The dash lists favourites first, then the running apps in
    `shell_app_compare`'s order: visible before all-minimised, then most recently used
    ([`dash.js`](https://gitlab.gnome.org/GNOME/gnome-shell/-/blob/main/js/ui/dash.js),
    [`shell-app.c`](https://gitlab.gnome.org/GNOME/gnome-shell/-/blob/main/src/shell-app.c)).
  - **Dot.** One dot per running app, however many windows it has (`AppIcon._updateRunningStyle`
    in [`appDisplay.js`](https://gitlab.gnome.org/GNOME/gnome-shell/-/blob/main/js/ui/appDisplay.js)).
  - **Click.** It activates the app, and a click on an app already in focus never minimises it.
    `shell_app_activate_window` takes the app's window that is on the active workspace, not
    minimised and most recently used. A minimised one comes back (`meta_window_activate`
    unminimises) only when the app has no visible window.
  - **Matching.** A Wayland window's app_id is matched to `<app_id>.desktop`
    ([`shell-window-tracker.c`](https://gitlab.gnome.org/GNOME/gnome-shell/-/blob/main/src/shell-window-tracker.c)).
    A window with no desktop entry becomes an app of its own (`window:N`), never grouped.
  - **Mutter** ([`window.c`](https://gitlab.gnome.org/GNOME/mutter/-/blob/main/src/core/window.c),
    [`workspace.c`](https://gitlab.gnome.org/GNOME/mutter/-/blob/main/src/core/workspace.c))
    gives the focus, after a minimise, to the most recently used window still showing, or to none.
    Struts shrink each monitor's work area.
- **Debian** ships GNOME with no extension
  ([meta-gnome](https://salsa.debian.org/gnome-team/meta-gnome)). **Ubuntu** adds Ubuntu Dock,
  a fork of Dash to Dock. Its override
  ([`10_ubuntu-dock.gschema.override`](https://github.com/ubuntu/dash-to-dock/blob/ubuntu-dock/schemas/10_ubuntu-dock.gschema.override))
  makes it:
  - fixed, on the left, across the whole edge;
  - focus-or-app-spread on click, so a focused app with one window stays as it is;
  - one dot per window, at most four
    ([`appIconIndicators.js`](https://github.com/ubuntu/dash-to-dock/blob/ubuntu-dock/appIconIndicators.js)).

  A fixed dock reserves its box as a strut, through the shell's `affectsStruts`
  ([`docking.js`](https://github.com/ubuntu/dash-to-dock/blob/ubuntu-dock/docking.js)).
- **KDE Plasma**'s task manager is a client, on KDE's own window-management protocol. By default
  it groups by program, and a click on the active single task minimises it (`minimizeActiveTaskOnClick`
  in [`main.xml`](https://invent.kde.org/plasma/plasma-desktop/-/blob/master/applets/taskmanager/main.xml),
  `activateTask` in [`TaskTools.js`](https://invent.kde.org/plasma/plasma-desktop/-/blob/master/applets/taskmanager/qml/code/TaskTools.js)).
  After a minimise, KWin activates the next window of its focus chain
  ([`activation.cpp`](https://invent.kde.org/plasma/kwin/-/blob/master/src/activation.cpp),
  [`focuschain.cpp`](https://invent.kde.org/plasma/kwin/-/blob/master/src/focuschain.cpp)).
- **COSMIC**'s app list is a client: it reads `ext-foreign-toplevel-list` and acts through COSMIC's
  own toplevel manager
  ([`cosmic-app-list`](https://github.com/pop-os/cosmic-applets/blob/master/cosmic-app-list/src/app.rs)).
  - **Click.** With one window, a click minimises the app if it has the focus and activates it
    otherwise. With more, a click opens a list of the windows.
  - **Indicator.** A dot for one window, a short bar for more.
  - **cosmic-comp** keeps minimised windows out of the layout, each with what it needs to come back
    (`Workspace::minimize` in
    [`workspace.rs`](https://github.com/pop-os/cosmic-comp/blob/master/src/shell/workspace.rs)).
    Its focus stack skips them
    ([`focus/mod.rs`](https://github.com/pop-os/cosmic-comp/blob/master/src/shell/focus/mod.rs)).
- **macOS**, the quality bar, shows a dot under each open app. It minimises a window into its app's
  icon or into a separate part of the Dock, by a setting
  ([Dock settings](https://support.apple.com/guide/mac-help/change-desktop-dock-settings-mchlp1119/mac)).

**What eQuanticOS does, and why:**

- **The dock is drawn by the compositor, as GNOME's dash is.** No upstream protocol lets a client dock
  both list windows and act on them, and the glass it will get needs what only the compositor sees.
  This is the top bar's reasoning, and the dock follows it.
- **The tiles stay in the order the apps opened.** GNOME re-sorts its running apps by recent use, so a
  tile can move under a hand reaching for it. macOS and the board keep a tile where it appeared.
- **One tile per app_id, and a window with no app_id gets its own**, as GNOME's tracker does. The name
  comes from the desktop entry, the same lookup the top bar already makes.
- **One dot per app, as GNOME and macOS draw it**, not one per window as Ubuntu Dock does. The board
  draws one, and how many windows an app has is the app switcher's to show.
- **A click brings the app's front window forward, and never minimises.** This is GNOME's rule: the
  visible window used last, or else the one minimised last. KDE and COSMIC minimise an app that
  already has the focus, which makes the same click do opposite things. Here, minimise has its own
  control.
- **A minimised window leaves the space**, as cosmic-comp's does, with its place kept to come back
  to. The keyboard goes to the window then on top, which is the most recently used one, since every
  activation raises a window. The space sends the client `wl_surface.leave`, and the window gets no
  frame callbacks until it is back. That is what xdg-shell asks a client to throttle on.
- **The compositor offers only maximise and minimise** in `wm_capabilities`, not Smithay's default
  four: a client hides what is not offered.
- **The dock reserves its room as a fixed dock's strut does**, plus the margin board 09 draws above it.

## 1. Where the dock lives

The dock is drawn by the compositor, above every window and below the pointer. It is centred across
the screen, 14 px above its bottom edge. Like the top bar, it is a picture on the CPU (eqos-chrome),
redrawn only when what it shows changes: its tiles, the tile under the pointer, or the tile held down.
With no app open, it is not drawn. The front window's popups (its menus) are drawn and reached above
the dock, since a menu may open past its window into the dock's band; every other window's popups
stay with their window, under the windows above it.

## 2. What it holds

The dock holds one tile per app with a placed window, the minimised ones included.

- **An app** is a window's app_id, recorded when the window is placed and again when its client
  changes it. A window with no app_id is an app of its own, and its tile's colour is chosen by the
  window rather than its title, so that it keeps it.
- **Order.** A new app's tile goes after the others, and it leaves when the app's last window closes.
- **Name.** It is the `Name` of `/usr/share/applications/<app_id>.desktop`, or else the title of the
  app's front window. `apps.rs` holds this lookup, cached per app_id, for the top bar and the dock
  both.
- **The tile** is 52 px with corners of 14, following board 07 at 1×:
  - Tiles are 10 px from the dock's ends and from each other, so the dock is `10 + 62n` px wide.
  - The dock's corners of 24 are the tile's 14 plus the 10 px inset: their curves share a centre.
  - Until apps ship icons, a tile shows the name's first letter as a capital, in Inter 22/600,
    white, centred by its ink.
  - Its colour is one of the board's tile colours (`#1F6FD1`, `#12A594`, `#5D6680`) or the brand's
    `#0050A0`, chosen by the app_id's FNV-1a hash. An app keeps its colour on every boot. White
    reads at 3 : 1 or more on each, which a large bold letter needs.
- **The running dot** is 4 px, 80 % of `#EEF1F8`, its bottom 8 px under the tile's. Every tile in
  this dock is running. A tile without the dot waits for pinned apps.
- **The background** is solid `#232838` inside a 1 px edge of 18 % white. These are the glass's
  fallback for reduced transparency and its static rim.

## 3. The pointer

- **Targets.** A tile's target is the dock's full height across the tile and half of each gap beside
  it, out to the dock's ends for the first and last. A pointer on the dock is always on a tile.
- **Hover.** The tile under the pointer rises 6 px, its dot with it. Its label shows above it: the
  app's name in Inter 12/400, `#EEF1F8`, padded 4 and 10, with corners of 10, its bottom 16 px above
  the raised tile, in the same solid glass.
- **Press.** A press with the left button compresses the tile to 0.92 and darkens it to 0.85. The
  keyboard stays where it is, as on the top bar.
- **Release.** A release over the same tile acts, and a release elsewhere cancels, as with the
  titlebar's controls. Acting raises the app's front window and gives it the keyboard: the app's
  window highest in the stack, or, if every one is minimised, the one minimised last, brought back
  first. A click on the active app's tile changes nothing.
- No motion yet: the board's 120 ms lift, the label's fade and the launch's breathing wait for the
  animation clock. Every state is drawn at its end.

## 4. Minimise

- **Enabled.** The titlebar's minimise control is enabled: amber on the active window, neutral on
  the others, acting on release like close and maximise.
- **Minimising** takes the window out of the space and keeps it in a list with its content's place.
  The window's `activated` state is cleared, since the space only clears it for the windows it holds.
  A window being dragged or resized is not minimised.
- **Focus.** If the window held the keyboard, the window then on top takes it, or none does. With no
  window focused, none is given the keyboard.
- **While minimised,** the window keeps committing. Its commits are taken (`Window::on_commit`) but not
  laid out, and it gets no frame callbacks.
- **Coming back.** A click on its app's tile maps the window back at its place, on top, then lays it
  out as its client's state says, in case it was maximised or restored while away. It is then given
  the keyboard.
- **Client requests.** A client's `set_minimized` minimises the window as the control does. Its
  `set_maximized` or `unset_maximized` brings a minimised window back first, since the request is
  for a window the user is meant to see.
- **Closing.** A minimised window that closes leaves the list, and its app leaves the dock if it was
  the app's last window.

## 5. The work area

The work area is the screen less the top bar's 28 px at the top and the dock's reserve of 100 px at
the bottom: 14 px below the dock, its 72 px, and 14 px above it. The 14 px above is where board 09's
maximised window stops. The reserve holds whether or not the dock has tiles, so that no window moves
when the first app opens. New windows are centred in the work area, and maximise fills it. On the
test's 1280 × 800 screen it runs from y = 28 to y = 700. Every window step of the desktop test
therefore moves up by half the reserve, 50 px, and maximise fills `0,60,1280x640`. Windows can still
be dragged over the dock's band, and the dock stays above them.

## 6. What the test reads

- **The dock.** The compositor reports `EQUANTICOS_DOCK apps="<name>, <name>, ..."` when a frame
  shows the dock's apps changed. It reports `EQUANTICOS_WINDOW_MINIMISED` and
  `EQUANTICOS_WINDOW_UNMINIMISED` with the window's geometry, the minimised one at its kept place.
- **Desktop entries.** The software and dma-buf probes now ship desktop entries, beside the GL
  probe's, so the three tiles read `S`, `D` and `G`.
- **The desktop test:**
  - holds the dock with three tiles to a reference picture, and reads each running dot;
  - rests the pointer on the middle tile and holds the raised tile and its label to a reference
    picture;
  - clicks the dma-buf app's tile and reads its window in front of the GL one, with the top bar
    naming it;
  - clicks the GL app's tile and reads the GL window back;
  - minimises the software window through its control, reads the desktop where it was, and holds
    the dock of one tile to a reference picture;
  - clicks the tile and reads the window back, before the maximise and restore steps.
- **Proof both ways.** The two titlebar references change, since minimise is drawn enabled. The
  corner, the top bar and the label do not: their pictures stay byte for byte, the corner's at its
  new place.
