# Design

## Prior art

Read on 2026-12-20, through each project's documentation and source on its default branch.
`docs/PRIOR-ART.md` names no area for booting an image by hand: the build's peers (Buildroot, Yocto)
and the image-based systems' (GNOME OS, mkosi for systemd) answer the first half, and the
compositor and shell's peers the second.

**Booting a built image with a screen.**

- **Upstream (QEMU).** QEMU serves VNC itself (`-vnc`), with password authentication through a
  `secret` object since 6.0 (`password-secret=`, [commit 6c6840e9](https://gitlab.com/qemu-project/qemu/-/commit/6c6840e9281cf2fd3b29d77f45b18949d4a83944));
  the toolbox's QEMU is Debian trixie's 10. The password is DES over a challenge, its first eight
  bytes only ([`ui/vnc.c`](https://gitlab.com/qemu-project/qemu/-/blob/master/ui/vnc.c#L2812-2842)),
  and QEMU's own security notes say a server with a password should listen on the loopback or a Unix
  socket alone ([`vnc-security.rst`](https://gitlab.com/qemu-project/qemu/-/blob/master/docs/system/vnc-security.rst#L12-43)).
  Keys from a viewer that sends keysyms are mapped through the `en-us` layout unless `-k` says
  otherwise ([`qemu-options.hx`](https://gitlab.com/qemu-project/qemu/-/blob/master/qemu-options.hx#L790-805)).
- **mkosi**, systemd's image builder: `mkosi vm` boots with the console on the terminal by default,
  and `Console=gui` adds `virtio-vga` and an SDL window on the build machine's own display
  ([`qemu.py`](https://github.com/systemd/mkosi/blob/main/mkosi/qemu.py#L1127-L1155)). It has no
  VNC. `systemd-vmspawn --console=gui` is the same idea ([`vmspawn.c`](https://github.com/systemd/systemd/blob/main/src/vmspawn/vmspawn.c#L3395-L3443)).
- **Fedora** runs VMs through libvirt, whose VNC and SPICE listen on 127.0.0.1 unless configured
  otherwise ([`qemu.conf.in`](https://gitlab.com/libvirt/libvirt/-/blob/master/src/qemu/qemu.conf.in#L77-84));
  libvirt keeps the password out of QEMU's command line and sets it over the monitor
  ([`qemu_process.c`](https://gitlab.com/libvirt/libvirt/-/blob/master/src/qemu/qemu_process.c#L3214-3230)).
  Fedora's openQA reads its test machines' screens and drives them over VNC: os-autoinst starts
  QEMU with `-vnc :N` and connects its own RFB client ([`backend/qemu.pm`](https://github.com/os-autoinst/os-autoinst/blob/master/backend/qemu.pm#L1084-L1127),
  [`consoles/VNC.pm`](https://github.com/os-autoinst/os-autoinst/blob/master/consoles/VNC.pm#L218-L330)),
  on every interface and with no password, inside its workers.
- **Debian** has no booter with a screen: `autopkgtest-virt-qemu` is `-nographic`, with SSH forwarded
  on 127.0.0.1 alone ([`autopkgtest_qemu.py`](https://salsa.debian.org/ci-team/autopkgtest/-/blob/master/lib/autopkgtest_qemu.py#L245-257));
  its openQA is os-autoinst too. **Ubuntu**'s YARF drives a desktop ISO over `-vnc :0`, open
  ([`using-the-vnc-backend.md`](https://github.com/canonical/yarf/blob/main/docs/how-to/using-the-vnc-backend.md)).
- **Yocto**'s `runqemu` opens a GTK or SDL window when the machine has a display, a VNC server on a
  Unix socket otherwise, and TCP VNC open to every host only with `publicvnc`
  ([`runqemu`](https://github.com/openembedded/openembedded-core/blob/master/scripts/runqemu#L1489-L1506)).
  **Buildroot**'s `start-qemu.sh` opens QEMU's window, `--serial-only` the console alone
  ([`readme.txt`](https://github.com/buildroot/buildroot/blob/master/board/qemu/x86_64/readme.txt)).
- **GNOME OS** boots a build with `utils/run-secure-vm.sh`: `virtio-vga-gl` and a SPICE viewer or a
  GTK window ([`run-secure-vm.sh`](https://gitlab.gnome.org/GNOME/gnome-build-meta/-/blob/master/utils/run-secure-vm.sh#L427-455));
  VNC only in its openQA tests.
- **Lima**, QEMU on macOS, is the closest: VNC on 127.0.0.1 with a password always on, a random
  eight-character one for each start, virtio keyboard and tablet ([`qemu.go`](https://github.com/lima-vm/lima/blob/master/pkg/driver/qemu/qemu.go#L982-L1007),
  [`hostagent.go`](https://github.com/lima-vm/lima/blob/master/pkg/hostagent/hostagent.go#L493-L534)),
  its reviewers asking for a password "even for localhost" ([lima#1004](https://github.com/lima-vm/lima/pull/1004#discussion_r934003196)).
  Lima and Tart open macOS's Screen Sharing with `vnc://:<password>@127.0.0.1:<port>`
  ([lima#1003](https://github.com/lima-vm/lima/issues/1003#issuecomment-1272383129),
  [Tart's `Run.swift`](https://github.com/cirruslabs/tart/blob/main/Sources/tart/Commands/Run.swift#L632-L639)),
  on ports other than 5900, where macOS's own Screen Sharing listens.

What eQuanticOS does differently: the others open a window on the machine that runs QEMU, and ours
runs in a Linux container that has none, so the screen goes over the network as openQA's and Lima's
do, but on the host's loopback and with a password, as libvirt, QEMU's notes and Lima ask, where
openQA's and YARF's are open on every interface. The devices are the ones the test boot reads, as
Lima's are. Unlike Lima, the password is printed: it lives as long as the boot and is shown only to
the person who started it, on the terminal that holds the boot's console; Lima's machines outlive the
command that started them.

**Opening the session's apps.**

- **Upstream (systemd).** `systemd-xdg-autostart-generator` makes a user unit
  (`app-<name>@autostart.service`) from each entry in the XDG autostart directories, after and part of
  `graphical-session.target`, wanted by `xdg-desktop-autostart.target`
  ([`xdg-autostart-service.c`](https://github.com/systemd/systemd/blob/main/src/xdg-autostart-generator/xdg-autostart-service.c#L622-L702)).
  That target and `graphical-session.target` refuse a manual start: systemd.special(7) says a
  session's own target binds `graphical-session.target` and wants `xdg-desktop-autostart.target`
  ([`systemd.special.xml`](https://github.com/systemd/systemd/blob/main/man/systemd.special.xml#L1471-L1538)).
  The generator is on in our systemd build, as in Fedora's, Debian's and Ubuntu's.
- **Fedora**'s GNOME reads the autostart directories in gnome-session itself, not through the target
  ([`gsm-session-fill.c`](https://gitlab.gnome.org/GNOME/gnome-session/-/blob/main/gnome-session/gsm-session-fill.c#L37-51)),
  and Mutter hands `WAYLAND_DISPLAY` to it, which passes it on to systemd's `SetEnvironment`
  ([`gsm-util.c`](https://gitlab.gnome.org/GNOME/gnome-session/-/blob/main/gnome-session/gsm-util.c#L401-428)).
- **KDE Plasma** ([`plasma-workspace.target`](https://invent.kde.org/plasma/plasma-workspace/-/blob/master/startkde/systemd/plasma-workspace.target#L13-19)),
  **niri** ([`niri.service`](https://github.com/niri-wm/niri/blob/main/resources/niri.service)) and
  **COSMIC** ([`cosmic-session.target`](https://github.com/pop-os/cosmic-session/blob/master/data/cosmic-session.target))
  each have a session unit that binds `graphical-session.target` and both wants and comes before
  `xdg-desktop-autostart.target`. niri imports `WAYLAND_DISPLAY` and the rest into the user manager
  before it says it is ready ([`main.rs`](https://github.com/niri-wm/niri/blob/main/src/main.rs#L240-L340));
  COSMIC starts its target only once its compositor is ready ([`main.rs`](https://github.com/pop-os/cosmic-session/blob/master/src/main.rs#L255-L263)).
  Sway's documented integration ([wiki](https://github.com/swaywm/sway/wiki/systemd-integration))
  and Fedora's sway-systemd ([`sway-xdg-autostart.target`](https://github.com/alebastr/sway-systemd/blob/main/units/sway-xdg-autostart.target))
  do the same from the compositor's configuration.

What eQuanticOS does: what Plasma, niri and COSMIC do, the environment first and then a session
target with the same four dependencies. Ours is a system unit that does it for the compositor, which
runs as a system service in its logind session rather than as a user unit; and it checks that the
autostart target came up, since systemd drops a job without failing anything when an ordering cycle
forms, which is what the explicit `Before=xdg-desktop-autostart.target` the others carry prevents.

## 1. A flag on `run`, not a property of the image

`./eqos run <image> --display` gives any image a screen; without the flag, `run` is what it was. The
desktop could have got its screen whenever it is run, but the wrapper decides whether to publish a
port before forge starts, from the arguments alone, without reading `image.toml`. A flag says it in
the one place both read. mkosi makes the same choice with `--console=gui`.

## 2. The devices a test boot already has

The screen is the one a test boot reads: virtio-gpu, with q35's default VGA turned off so it is the
only display, a virtio keyboard, and a virtio tablet. A person sees what the test proves, and the
tablet is an absolute pointer, which is what a VNC viewer sends: the pointer lands where the viewer's
cursor is, with no grab and no drift. The serial console stays on the terminal (`-nographic` still
puts it there and muxes the monitor), so the root shell and `Ctrl-A X` work as before.

## 3. VNC, served by QEMU in the toolbox

The toolbox is a Linux container, and on a Mac it runs in Docker's virtual machine: QEMU in it cannot
open a window on the Mac's screen. GTK or SDL would need an X or Wayland server on the host, which
macOS does not have, and SPICE needs a client macOS does not ship. VNC is a network protocol QEMU
serves itself, and macOS ships a VNC viewer, Screen Sharing. QEMU listens on display 0, port 5900,
on every address of the container; the container is reached only through the port the wrapper
publishes, and through Docker's bridge by other containers.

## 4. A password for each boot

QEMU's VNC server offers password authentication (`password-secret=`) or none. The screen is a root
session, and the port is open to every process and every user on the host's loopback, and to every
container on Docker's bridge network, so a boot gets a password of its own: eight characters (VNC
reads no more) of lower-case letters and digits without the ones that read alike, from
`/dev/urandom`. forge writes it to a file in the toolbox's own `/tmp`, readable by its owner alone,
and hands QEMU the file, so it is on no command line; it is removed when QEMU exits. forge prints it
with the address, and with the `vnc://:<password>@localhost:<port>` form that `open` hands to Screen
Sharing. VNC's password authentication is DES over a challenge: it keeps others out of a screen on the
loopback, and is no protection on a network, which this port never reaches.

The boot's log follows those lines on the same terminal and buries them in seconds: the first person
to try it had to look for them. `./eqos screen` finds them again without keeping the password
anywhere else: on the host, it takes the container that publishes `EQOS_VNC_PORT` and runs the
toolbox's image (another program may hold the port), reads the password from the file QEMU reads, and
opens `vnc://:<password>@localhost:<port>`, or prints it with `--url`. It needs no toolbox build, and
works only while the boot runs, since the file goes with the container.

## 5. The host's loopback, port 5901, for `run --display` only

`./eqos` publishes the port as `127.0.0.1:5901:5900`: on the host's loopback alone, never its other
addresses, so the machine's network never reaches the screen. 5901 because macOS's own Screen Sharing
service listens on 5900 when it is on. `EQOS_VNC_PORT` changes it, and reaches forge so it prints
the address the host uses. The port is published only for `run` with `--display`: every other
command starts its container with no port, so two tests at once, or a test while a run is open,
never compete for one.

## 6. The session's apps, through systemd's XDG autostart

A test boot's windows are opened by `boot-check`, in the order the test drives them, and only in a
test boot. An interactive boot needs windows of its own to be worth trying: at least one to drag,
and two for the dock to switch between and the snap assist to offer. They are the probes the test
already uses: `probe-client --stay` (software, 640x400) and `probe-dmabuf` (480x300); both stay until
their window is closed. `probe-gl` is left out, since it exits on its first click and gives up after
two minutes.

Opening apps when a session starts is what XDG autostart is for, and systemd already does it:
`systemd-xdg-autostart-generator` turns each entry in `/etc/xdg/autostart` into a user unit wanted by
`xdg-desktop-autostart.target`. That target, like `graphical-session.target`, cannot be started by
hand: a session's own target pulls it in, as systemd.special(7) says and as GNOME, Plasma and niri do.
So the desktop image has:

- `equanticos-session.target`, a user unit: it binds `graphical-session.target` and wants
  `xdg-desktop-autostart.target`, and comes before both, as Plasma's, niri's and COSMIC's do. The
  `Before=xdg-desktop-autostart.target` is not optional: a target is ordered after what it wants
  unless told otherwise, the apps are after `graphical-session.target`, and the cycle that closes
  makes systemd drop the autostart target's job, with nothing failed and no app started. The first
  boot of this design did exactly that;
- `equanticos-session.service`, a system unit after the compositor: outside a test boot
  (`ConditionKernelCommandLine=!equanticos.test`, as `equanticos-console.service` has), it sets
  `WAYLAND_DISPLAY` in the environment of the session's user manager, root's, starts the target
  there, and waits up to a minute for `xdg-desktop-autostart.target` to be active. A dropped job, or
  any other failure, is then a failed system unit, which `boot-check` reports on the console with its
  journal, instead of a session that comes up with no apps;
- the two autostart entries, and a drop-in that holds the dma-buf probe until the software probe has
  drawn its window. The compositor centres every new window, and the software one is the larger: the
  dma-buf one, opened first, would be hidden under it. The compositor's own facts reach a file only
  in test boots, so the drop-in reads the software probe's `EQUANTICOS_CLIENT_SHOWN` line in the
  journal.

They live in the desktop image's overlay, not in the compositor's package: which apps a session opens
is the image's choice, and the probes are this image's. The session's target moves to the compositor's
package when a login starts the session (#8).

## 7. A check that uses it the way a person does

`./eqos test` cannot prove this: a test boot is `equanticos.test=1` by definition, which turns the
session's apps off, and its screen is read through QMP inside the toolbox, never through the port the
host reaches. `scripts/check-desktop-over-vnc.py` runs `./eqos run desktop --display` in a
pseudo-terminal, as a person's terminal is, and is a VNC client on the host: it fails on a server
that takes a wrong password or offers no authentication, on the port answering on the host's
outward address, on a screen that does not show the session's windows and dock, and on a drag or a
key that does not reach the compositor. It powers the guest off from the console and requires a clean
exit. CI cannot boot the desktop, so it runs the script's `--self-test`, which checks the DES it uses
(through `openssl`, as Python's standard library has none) against FIPS 81's example.

## Risks

- **The keyboard is QEMU's US layout.** A viewer that sends keysyms, as Screen Sharing does, has them
  mapped to US key codes; nothing in the desktop types text yet. QEMU's raw-scancode extension, which
  other viewers send, would not have this limit.
- **It is slow on a Mac.** An Apple Silicon host emulates x86_64 (TCG), and llvmpipe draws on that
  emulated CPU: the desktop responds, but not at its real pace.
- **The screen is 1280x800.** virtio-gpu's default; the compositor takes the preferred mode, and the
  test's pixels are measured at that size.
