# Proposal

Closes #92, a User Story under #2 (The desktop).

## Why

The desktop can be seen today only in the pictures its test boot leaves in
`out/images/desktop/screens/`. `./eqos run <image>` boots QEMU with `-nographic` and no display
device: the serial console reaches the terminal, the compositor has no screen, and nobody can move a
window by hand. The person building eQuanticOS on a Mac has no way to try the desktop as it stands.

## What Changes

- **`./eqos run <image> --display`** boots the image with a screen: a virtio-gpu display, a virtio
  keyboard and a virtio tablet, the same devices a test boot reads and drives through QMP. QEMU
  serves the screen over VNC inside the toolbox, and asks for a password forge makes for that boot
  and prints with the address. The serial console stays in the terminal, and `Ctrl-A X` still quits.
  Without `--display`, `run` is what it was.
- **`./eqos` publishes the VNC port on the host's loopback only**, `127.0.0.1:5901` by default
  (`EQOS_VNC_PORT` changes it; the Mac's own Screen Sharing holds 5900), and only for
  `run --display`: every other command starts its container as before, with no port, so two tests or
  a test and a run never compete for one. macOS opens the screen in Screen Sharing:
  `open 'vnc://:<password>@localhost:5901'`.
- **`./eqos screen` opens it again**, from another terminal, once the boot's log has scrolled the
  printed address away: it finds the toolbox's container that publishes the port, reads the boot's
  password there, and opens the screen in Screen Sharing (`--url` prints the address instead).
- **Outside a test boot, the desktop session opens its autostart apps.** Once the compositor is
  ready, a unit of the desktop image hands its Wayland socket to the session's user manager and
  starts `xdg-desktop-autostart.target`, whose apps systemd's XDG autostart generator makes from
  `/etc/xdg/autostart`. The desktop image lists two there: the software probe's window, and the
  dma-buf probe's on top of it once the first is drawn. So an interactive boot shows the top bar, the
  dock with two apps, and two windows to move, snap, resize, minimise and close. Test boots start
  none of them: the test's own clients stay the only windows, in the order it drives them.
- **A check boots it the way a person does and reads it over VNC from the host**:
  `scripts/check-desktop-over-vnc.py` runs `./eqos run desktop --display` in a terminal of its own,
  connects with the password forge printed (a wrong one must be refused, and the port must be closed
  on the host's other addresses), reads the session's windows and dock off the screen, drags a window
  to the left edge and presses Escape through VNC, then powers the machine off from the console.

Parts reached: forge (`boot.rs`, `main.rs`), the `./eqos` wrapper, the desktop image's overlay (two
autostart entries, a drop-in that orders them, and the unit that starts them), a new script and its
self-test in CI. No recipe changes and no source is added: the XDG autostart generator and its
target are already in the systemd package. The kernel and the compositor do not change.

## Capabilities

- `interactive-boot` (new): booting an image to use it by hand, with a screen shown over VNC.
- `sessions` (modified): the desktop session opens its autostart apps outside test boots.
