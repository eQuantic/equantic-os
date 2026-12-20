# Tasks

## 1. A screen over VNC

- [x] 1.1 forge: `run --display` adds virtio-gpu, the virtio keyboard and tablet, and a VNC server on
  the toolbox's port 5900 that asks for a password made for the boot, read from a file only its owner
  can read; forge prints the host's address and the password
- [x] 1.2 forge's unit tests: the command line of a run with and without a display, and of a test;
  the password's alphabet and length, and the file's mode
- [x] 1.3 `./eqos` publishes the port on `127.0.0.1:${EQOS_VNC_PORT:-5901}` for `run --display` only,
  and passes `EQOS_VNC_PORT` to forge
- [x] 1.3a `./eqos screen` opens the running boot's screen from another terminal, with its password
  read from the container; `--url` prints it. Check: it gives the running boot's address, and refuses
  a free port and a port another program's container holds
- [x] 1.4 Check: `cargo test` passes; with the password option dropped from the VNC server, the unit
  test fails

## 2. The session's autostart apps

- [x] 2.1 the desktop overlay: autostart entries for the software and dma-buf probes, a drop-in that
  opens the dma-buf probe once the software probe has drawn, and a unit that starts
  `xdg-desktop-autostart.target` outside test boots
- [x] 2.2 the session's start fails its unit, which `boot-check` reports, when the autostart target
  does not come up. Check: with the session's target missing `Before=xdg-desktop-autostart.target`,
  the boot reports `EQUANTICOS_BOOT_FAIL` naming `equanticos-session.service`
- [x] 2.3 Check: `./eqos test desktop` passes, its dock holding the test's three apps alone

## 3. The check over VNC

- [x] 3.1 `scripts/check-desktop-over-vnc.py`: boots `./eqos run desktop --display` in a terminal of
  its own, refuses a wrong password, finds the port closed on the host's outward address, reads the
  session's windows and dock, drags a window to the left edge and holds it until the snap preview
  shows, lets go and presses Escape over VNC, powers off from the console; keeps its screenshots in
  `out/images/desktop/vnc/`
- [x] 3.2 its `--self-test` (DES and the VNC key) runs in CI
- [x] 3.3 Check: the script passes; with the session's apps not started (the session's target without
  `Before=xdg-desktop-autostart.target`, whose ordering cycle drops them), it fails on the session's
  screen

## 4. Every image forge reaches

- [x] 4.1 `./eqos test minimal`, `base`, `disk` (its scenarios too) and `desktop` pass

## 5. Documentation

- [x] 5.1 README: how to try the desktop
- [x] 5.2 the wiki, in all five languages, on a branch named like this pull request's: Commands
  (`run --display`), Getting started (trying the desktop), Toolbox (the published port), Images (what
  an interactive desktop boot shows), Testing (the check over VNC)
