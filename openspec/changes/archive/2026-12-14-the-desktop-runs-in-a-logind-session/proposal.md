# Proposal

Closes #5, a Feature under #2 (The desktop).

## Why

The compositor takes its display and input devices through libseat's builtin backend: it runs as
root, opens the devices itself, and nothing on the system knows a graphical session exists. Every
desktop service that comes next (the lock screen, power and suspend, switching users, notifications,
portals) asks logind about sessions and seats and talks over D-Bus, and none of that exists yet.
Without a system bus, the disk image also had to stand in for systemd's own boot health check with a
script of ours.

## What Changes

- **Every image with systemd has a system bus**, run by dbus-broker, the broker Fedora and Arch use,
  with a user bus for each user's service manager. logind starts on every boot, since it needs only
  the bus.
- **The compositor runs in a logind session** on seat0 and VT 1, opened through PAM by its unit, and
  libseat takes the display and input devices from logind. The builtin backend is no longer built,
  so a compositor that cannot reach logind fails instead of opening the devices itself.
- **Linux-PAM is built**, with only what opening a session needs: `pam_systemd` registers the
  session, and passwords come with the login (#8). Its build needs libcrypt, which glibc no longer
  ships, so **libxcrypt** is built too, as Fedora, Debian and Arch take it.
- **The disk image's boot health check is systemd's own**, `systemd-boot-check-no-failures`, in
  place of `equanticos-health-check`, which only stood in for it until there was a bus.
- **The desktop test checks the session**: the compositor names its session, and the boot report
  carries the session's seat, VT, type and state, and whether the user bus answers.

Parts reached: four new recipes (`expat` 2.11.0, `dbus-broker` 37, `libxcrypt` 4.5.2,
`linux-pam` 1.7.4), the `systemd`
recipe (logind and PAM on), the `seatd` recipe (logind backend only), the `eqos-desktop` recipe (the
compositor's unit and its PAM service), the compositor (`main.rs`, `state.rs`), the base overlay
(`boot-check`), the disk overlay (the health check goes), and the base, desktop and disk images. Each
new source is the release asset on GitHub, its sha256 the digest GitHub records for it, and its
detached signature verified in the toolbox as a good signature from the project's release manager:
Sebastian Pipping for expat (primary key 3176EF7DB2367F1FCA4F306B1F9B0E909AF37285), David Rheinsberg
for dbus-broker (BE5FBC8C9C1C9F60A4F0AEAE7A4F3A09EBDEFF26), Björn Esser for libxcrypt
(678CE3FEE430311596DB8C16F52E98007594C21D, his key taken from the release and from his GitHub
account) and Dmitry V. Levin for Linux-PAM (7BECFE3AF7B280BB52FF77F104BA4521C996DDE1), each key
taken from the maintainer's GitHub account. The kernel and forge do not change.

## Capabilities

- `sessions` (new): the system bus, logind, and the compositor's session on seat0.
