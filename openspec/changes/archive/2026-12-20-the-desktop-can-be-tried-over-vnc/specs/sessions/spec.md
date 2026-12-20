## ADDED Requirements

### Requirement: The desktop session opens its autostart apps outside test boots

Outside a test boot, the desktop image SHALL, once the compositor is ready, set `WAYLAND_DISPLAY` in
the environment of the session's user manager and start `xdg-desktop-autostart.target` there, so the
apps systemd's XDG autostart generator makes from `/etc/xdg/autostart` open in the session. The
desktop image SHALL list the software probe and the dma-buf probe there, the dma-buf probe opening
once the software probe has drawn its window, so it lands on top. A test boot SHALL start none of
them.

#### Scenario: An interactive boot shows two windows and their apps

- **WHEN** `scripts/check-desktop-over-vnc.py` boots the desktop image with
  `./eqos run desktop --display`
- **THEN** the screen shows the top bar's glass, the software probe's window, the dma-buf probe's
  window on top of it, and a running dot under each of the dock's two tiles

#### Scenario: A test boot opens only the test's clients

- **WHEN** the desktop image boots in a test boot
- **THEN** the compositor reports `EQUANTICOS_DOCK apps="Software Probe, DMA-BUF Probe, GL Probe"`,
  the test's three clients alone, and the test passes
