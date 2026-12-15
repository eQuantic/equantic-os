# Tasks

## 1. The bus

- [x] 1.1 `expat` recipe, 2.11.0, with a check that the library is x86-64 and the pkg-config file is there
- [x] 1.2 `dbus-broker` recipe, 37, with the launcher, the bus configuration, the `dbus.socket` units
  and the `dbus` user; checks fail when any of them is missing
- [x] 1.3 base, desktop and disk images list `expat` and `dbus-broker`; only the desktop lists
  `linux-pam`
- [x] 1.4 Check: `./eqos test base` passes, and its report names the bus and logind as running; with the
  bus left out of the image, the boot report fails
- [x] 1.5 Both buses start services on demand from the standard service directories. Check: the report
  says `activatable=yes`; with the directories left out of the configuration, it fails with
  `bus-activation`

## 2. Sessions

- [x] 2.0 `libxcrypt` recipe, 4.5.2, which Linux-PAM's build needs; checks fail when the library,
  its header or its pkg-config file is missing
- [x] 2.1 `linux-pam` recipe, 1.7.4, without `pam_unix`, its vendor directory `/usr/lib`; checks fail
  when `pam_permit` or `pam_rootok` is missing
- [x] 2.2 `systemd` recipe: logind and PAM on; its `systemd-user` stack without `pam_unix`, checked
- [x] 2.3 `seatd` recipe: libseat with the logind backend only, checked
- [x] 2.4 the compositor's unit opens a session through its PAM service, on VT 1; the compositor
  names its session in its ready line
- [x] 2.5 `boot-check` reports the session's seat, VT, type and state, and whether the user bus answers
- [x] 2.6 Check: `./eqos test desktop` passes with the session read back; with the PAM service
  missing, the compositor does not start and the test fails

## 3. The health check

- [x] 3.1 the disk image's `boot-complete.target` requires `systemd-boot-check-no-failures.service`;
  `equanticos-health-check` goes
- [x] 3.2 Check: `./eqos test disk` passes, every scenario, rollback included

## 4. Documentation

- [x] 4.1 README: the bus, logind and the session
- [x] 4.2 the wiki, in all five languages, on a branch named like this pull request's: Packages,
  Recipes, Images, Testing, Graphics (the compositor's session), Updates (the health check), the
  Roadmap and the Changelog
