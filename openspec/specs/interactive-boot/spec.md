# interactive-boot Specification

## Purpose
Booting an image to use it by hand: `./eqos run` with the serial console in the terminal, and with
`--display` a screen, a keyboard and a tablet, shown over VNC on the host's loopback.

## Requirements

### Requirement: An image boots with a screen shown over VNC

`./eqos run <image> --display` SHALL boot the image with a virtio-gpu screen, a virtio keyboard and
a virtio tablet, with the serial console in the terminal as without `--display`, and SHALL serve the
screen through a VNC server in the toolbox that asks for a password made for that boot and offers no
other authentication. forge SHALL print the address the host reaches and the password before the
boot. The pointer and the keyboard of a VNC client SHALL reach the guest. Without `--display`, the
boot SHALL get no screen device and no VNC server.

#### Scenario: The desktop is read over VNC with the password forge printed

- **WHEN** `scripts/check-desktop-over-vnc.py` boots the desktop image with
  `./eqos run desktop --display`
- **THEN** a VNC client on the host, with the password forge printed, reads a 1280x800 screen
- **AND** the server offers password authentication alone, and refuses a wrong password

#### Scenario: The pointer and the keyboard reach the guest

- **WHEN** the check drags the dma-buf window's bar to the left edge through VNC and holds it there
- **THEN** the screen shows the left half's snap preview
- **AND WHEN** it lets go, then presses Escape
- **THEN** the screen shows the window in the left half with the right half dimmed by the snap
  assist, and then the right half no longer dimmed

#### Scenario: A run without a display has only the console

- **WHEN** forge builds the QEMU command line of a run without `--display`
- **THEN** it has `-nographic` and no `-device`, `-vnc`, `-qmp` or `-object` option, as forge's unit
  tests assert

#### Scenario: The console stays the way out

- **WHEN** the check types `systemctl poweroff` on the console of a run with a display
- **THEN** the guest powers off and `./eqos` exits with status 0

### Requirement: The host reaches the screen on its loopback only

`./eqos` SHALL publish the toolbox's VNC port on the host's `127.0.0.1` only, never on its other
addresses, at `EQOS_VNC_PORT` (5901 by default), and only for `run --display`; every other command
SHALL start its container with no published port.

#### Scenario: The port is closed on the host's other addresses

- **WHEN** `scripts/check-desktop-over-vnc.py` runs the desktop with `--display`
- **THEN** the VNC port answers on `127.0.0.1`
- **AND** a connection to the same port on the host's outward address is refused

#### Scenario: Other commands publish nothing

- **WHEN** `./eqos test <image>` runs
- **THEN** its container publishes no port, as `docker ps` shows

### Requirement: The screen of a running boot can be opened again

`./eqos screen` SHALL open, from the host, the screen of the boot that `./eqos run --display` serves
on `EQOS_VNC_PORT`, with that boot's password read from its toolbox container, and with `--url`
SHALL print the address with the password instead. It SHALL fail with a message when no toolbox
container publishes the port.

#### Scenario: The address is found again

- **WHEN** `scripts/check-desktop-over-vnc.py` runs `./eqos screen --url` during its boot
- **THEN** it prints `vnc://:<password>@localhost:<port>` with the password forge printed

#### Scenario: Nothing to open

- **WHEN** `./eqos screen` runs with no toolbox container publishing the port, or with another
  program's container on it
- **THEN** it says no `./eqos run --display` is serving a screen there, and exits with status 1
