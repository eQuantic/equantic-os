# Design

## 1. dbus-broker, not the reference daemon

The bus is dbus-broker: systemd's own bus implementation is a library (sd-bus), not a broker, and of
the two brokers, dbus-broker is the one built for systemd (it is socket-activated, reports readiness
and reloads through systemd, and leaves the policy files' semantics as the reference daemon defines
them). It needs expat, for the launcher's XML configuration, and libsystemd. Its helper libraries
(c-util) come inside the release tarball as Meson subprojects, so they need no recipe of their own.

dbus-broker ships its service units but not the policy every distribution takes from the reference
`dbus` package: the bus configuration files (`/usr/share/dbus-1/system.conf` and `session.conf`), the
`dbus.socket` units and the `dbus` system user. The recipe writes them itself, following the
reference daemon's defaults: on the system bus, nothing may own a name or call a method unless a
service's own policy file in `system.d` allows it; on the user bus, the user may do anything.

dbus-broker takes its unit and catalog directories from systemd's pkg-config file, with no option of
its own. pkgconf prefixes every path variable with the sysroot, which put the units under the
sysroot's path inside the package; the recipe asks for pkg-config's own rules
(`PKG_CONFIG_FDO_SYSROOT_RULES=1`), which prefix only `-I` and `-L`, and fails if anything lands under
the sysroot's path again.

## 2. logind on every image with systemd

logind is part of the systemd package, and it starts on every boot of an image that has it. It needs
a system bus and nothing else, so every image with systemd gets dbus-broker: base, desktop, disk.
The initrd does not run logind and gets no bus.

systemd 262 loads libpam with `dlopen`, only for a unit that names `PAMName=`: none of its binaries
links it, and neither does `pam_systemd`. So only the image that opens a session, the desktop,
ships Linux-PAM; base, disk and the initrd need nothing new but the bus.

## 3. A session through PAM, opened by the unit

A logind session is created by `pam_systemd` when a PAM stack runs: that is how getty's login, a
display manager and `systemd --user` get theirs. The compositor's unit says `PAMName=eqos-compositor`
and `TTYPath=/dev/tty1`, so systemd runs the `eqos-compositor` PAM service before starting it, and
`pam_systemd` registers a session of type `wayland` on seat0 and VT 1. That stack has
`pam_systemd` as `required`: a compositor that gets no session does not start. This is the setup
cage documents for a kiosk, and the one a display manager's greeter replaces later.

Linux-PAM is built without `pam_unix`, which checks passwords: no stack here authenticates anyone.
Its build still needs libcrypt, which glibc 2.44 no longer ships, so libxcrypt is built (its strong
hashes and glibc's, without the old `libcrypt.so.1` interface). The library does not link it, so no
image ships it yet; `pam_unix` will, with the login. systemd's own `systemd-user` stack, which `user@.service` runs, asks
`pam_unix` for the account's expiry; the systemd recipe swaps that line for `pam_permit` and fails if
the line it replaces is gone. Passwords, `pam_unix` and the real login come with #8.

PAM reads its vendor configuration from `/usr/lib/pam.d`, where systemd installs its stacks, so
`/etc/pam.d` stays empty and an update replaces the stacks with `/usr`.

`pam_systemd` gives the session its runtime directory, `/run/user/0`, in `XDG_RUNTIME_DIR`: the
Wayland socket is `/run/user/0/wayland-0`, and the unit's own `/run/equanticos-desktop` goes. The
session's VT is the unit's terminal, so what the compositor reports for the boot test goes to
`/dev/console` instead (`StandardOutput=file:/dev/console`), as it did before.

The compositor still runs as root. Running it as a user of its own needs accounts, which come with
onboarding (#7) and the login (#8); logind gives root sessions as it gives anyone's.

## 4. libseat through logind only

seatd is built with the logind backend and without the builtin one. With the builtin backend still
there, a compositor that could not reach logind would quietly open the devices itself, and the test
would pass on the old path. With logind the only backend, that compositor fails to start, and the
test fails. The compositor names its session (`session=` in its ready line, from `XDG_SESSION_ID`),
and the boot report reads the session back from logind.

## 5. The user bus

`systemd --user` starts for the compositor's session, as for any session of class `user`. The user
bus is dbus-broker's user unit behind a `dbus.socket` user unit at `$XDG_RUNTIME_DIR/bus`, where
clients look for it. The boot report says whether it answers.

## 6. systemd's own boot health check

`equanticos-health-check` existed because `systemd-boot-check-no-failures` asks PID 1 over the
system bus (`sd_bus_open_system`), and there was none. With dbus-broker in the disk image, systemd's
own check is the one `boot-complete.target` requires. The rollback scenario still proves it: a
version with a failed unit never gets its boot blessed.
