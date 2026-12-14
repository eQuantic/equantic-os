# sessions Specification

## Purpose
The system bus and logind every image with systemd runs, the compositor's logind session on seat0,
and the boot health check the bus makes possible.

## Requirements

### Requirement: Every image with systemd has a system bus and logind

Every image whose init is systemd SHALL run a D-Bus system bus, provided by dbus-broker, and
systemd-logind on it, and a boot SHALL reach a running state with both up and no unit failed.

#### Scenario: The base image boots with a bus and logind

- **WHEN** the base image boots in a test boot
- **THEN** its boot report says `EQUANTICOS_BOOT_OK` with `state=running`
- **AND** the report names the bus and logind as running

#### Scenario: The bus starts services on demand

- **WHEN** the base image boots in a test boot
- **THEN** the system bus lists logind's name among the names it can activate, and the report says
  `activatable=yes`
- **AND** with the bus configuration's service directories left out, the report says
  `problems: bus-activation` and the boot fails

#### Scenario: dbus-broker is built without its launcher

- **WHEN** the dbus-broker recipe installs no `dbus-broker-launch`, or no bus configuration
- **THEN** the recipe fails

### Requirement: The compositor runs in a logind session on seat0

The compositor SHALL run in a logind session of type `wayland` on seat0 and VT 1, opened through PAM
by its unit, and SHALL take the display and input devices through logind only.

#### Scenario: The desktop's session is read back from logind

- **WHEN** the desktop image boots in a test boot
- **THEN** the compositor's ready line names its session
- **AND** the boot report says the session is on `seat0`, VT `1`, of type `wayland`, and `active`
- **AND** the user bus of the session's user answers

#### Scenario: libseat keeps another backend

- **WHEN** the seatd recipe builds libseat with any backend other than logind
- **THEN** the recipe fails

### Requirement: A boot is blessed by systemd's own health check

On disk images, `boot-complete.target` SHALL require `systemd-boot-check-no-failures.service`, and a
boot with a failed unit SHALL NOT be blessed.

#### Scenario: A version that fails a unit is rolled back

- **WHEN** the disk image's rollback scenario installs a version with a unit that fails
- **THEN** its boots are not blessed, and systemd-boot returns to the previous version
