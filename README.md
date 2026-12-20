# eQuanticOS

A Linux distribution built from source, aiming at macOS-level quality on a
small set of reference hardware.

This repository holds the base system: the recipes that build every component
from source, the images that combine them, and `forge`, the Rust tool that
does both.

The documentation, from a first build to how updates and rollbacks work, is
in the [wiki](https://github.com/eQuantic/equantic-os/wiki). The work is on the
[board](https://github.com/orgs/eQuantic/projects/18); how to contribute is in
[CONTRIBUTING.md](CONTRIBUTING.md), and the rules every change follows in
[CLAUDE.md](CLAUDE.md) and [AGENTS.md](AGENTS.md).

## Requirements

Docker. Everything else (cross compilers, Rust, QEMU) runs inside the toolbox
container defined in `toolbox/Containerfile`. The host may be arm64 (Apple
Silicon): the toolbox runs natively and cross-compiles to x86_64.

## Usage

```bash
./eqos list                 # recipes and whether each is built
./eqos build glibc          # build a recipe and its dependencies
./eqos image minimal        # assemble images/minimal into out/images/minimal
./eqos test minimal         # boot it headless; passes only on its marker
./eqos test disk --only rollback   # one test of an image: "boot" or a scenario
./eqos run minimal          # boot it with the console here (Ctrl-A X quits)
./eqos run desktop --display   # and with a screen, shown over VNC
```

In a git worktree, `./eqos` builds into the main checkout's `out/`: packages are
stored by their build keys, so a worktree reuses everything already built.

## Try the desktop

```bash
./eqos run desktop --display
```

Before the boot, forge prints the screen's address and a password made for this boot:

```text
  screen  vnc://localhost:5901  password k7mq2xae
          macOS: open 'vnc://:k7mq2xae@localhost:5901'
          later, from another terminal: ./eqos screen
```

The `open` line opens it in macOS's Screen Sharing; any VNC viewer will do. The boot's log soon
scrolls those lines away: `./eqos screen`, from another terminal, opens the screen of the boot that is
running, reading its password from the toolbox's container (`./eqos screen --url` prints the
address instead). The image gets a
virtio-gpu screen, a keyboard and a tablet, and QEMU serves the screen over VNC inside the toolbox.
`./eqos` publishes that port on the host's `127.0.0.1` alone, at `EQOS_VNC_PORT` (5901 by default,
since Screen Sharing itself holds 5900), and only for `run --display`. The serial console stays in
the terminal, with its root shell, and `Ctrl-A X` quits.

The desktop shows its top bar, its dock and two windows to try: drag one by its bar, snap it to a
side or a corner, resize it from an edge, minimise it to the dock and back. Closing a window ends its
app until the next boot. `scripts/check-desktop-over-vnc.py` boots it this way and checks it from the
host over VNC.

## Layout

| Path | What |
|---|---|
| `recipes/<name>/recipe.toml` | how to build one component; other files in the folder are inputs too |
| `images/<name>/image.toml` | kernel, packages, kernel command line and boot test of an image |
| `images/<name>/overlay/` | files copied over the image's root filesystem |
| `forge/` | the build tool |
| `toolbox/` | the build container |
| `docs/PRIOR-ART.md` | how upstream, Fedora, Debian, Ubuntu and the closest peers built each area, where a design starts |
| `out/` | downloads, packages, logs and images (not committed) |

## How a build works

1. A recipe's **key** is a hash of every file in its folder plus the keys of
   its dependencies. A package with that key already in `out/pkgs/` is reused.
2. The source tarball is downloaded once to `out/sources/` and refused unless
   its sha256 matches the recipe.
3. The build script runs in a scratch tmpfs with a **sysroot** holding every
   dependency, so it compiles against what we built, not the toolbox's
   libraries. It gets `SRC`, `SYSROOT`, `DESTDIR`, `FILES`, `TARGET`,
   `CROSS_COMPILE` and `JOBS`, plus three opt-in ways to aim a build system at
   the target and the sysroot: `. "$TOOLCHAIN_ENV"` (sets `CC`, pkg-config and
   `HOST_ARGS` for autotools), `--cross-file "$MESON_CROSS_FILE"` (meson) and
   `-DCMAKE_TOOLCHAIN_FILE="$CMAKE_CROSS_TOOLCHAIN"` (CMake).
4. What it installs into `DESTDIR` becomes `out/pkgs/<name>-<key>.tar.zst`.
   Packages are tarballs because the host volume may be case-insensitive and
   the kernel headers are not.

The root filesystem uses a merged `/usr`: `/bin`, `/sbin`, `/lib` and `/lib64`
are symlinks into `/usr`, created only by the `filesystem` recipe. forge
refuses a package that ships any of them as a real directory.

## Images

| Image | PID 1 | Its test passes when |
|---|---|---|
| `minimal` | a busybox shell script | `/init` runs glibc itself |
| `base` | systemd | `systemctl is-system-running --wait` says `running`: no unit failed, and the system bus (dbus-broker) and logind are up |
| `disk` | systemd, from a GPT disk via UEFI | as `base`, plus `/usr` is erofs from a usr slot, root is ext4, systemd-boot booted it and DHCP gave an address; then its update scenarios |
| `desktop` | systemd | as `base`, plus the compositor draws with OpenGL ES and shows three clients' windows (wl_shm, linux-dmabuf, EGL) in its frames, with their rounded corners and shadows, resizes one from its edges, the pointer the test moves, passes the test's click to the EGL client, and moves, closes, maximises and restores windows through their bars, each read back from the screen |

`base` masks two things for now: `getty.target` (there is no `agetty` yet; a
root shell on the serial console stands in, outside test boots) and
`systemd-firstboot`, whose place the eQuanticOS onboarding will take.

## The disk image

`./eqos image disk` writes `out/images/disk/disk.raw`, a GPT disk that boots
like a sealed-system OS:

| Partition | Filesystem | Holds |
|---|---|---|
| ESP | vfat, 512M | systemd-boot and one UKI per installed version |
| usr slot A (`equanticos_<version>`) | erofs, read-only | `/usr`: the whole OS |
| usr slot B (`_empty`) | none yet | where the next version gets written |
| root (`equanticos-root`) | ext4 | `/etc`, `/var`, `/home` |

A **UKI** (unified kernel image) is the kernel, the initrd and the kernel
command line in one EFI file. Each UKI's command line mounts its own /usr slot
(`mount.usr=PARTLABEL=equanticos_<version>`), so switching versions is
booting another UKI, and a failed version can be left by booting the old one.

The partitions are defined in `images/disk/repart.d/` and created by
systemd-repart without root or loop devices. Their `Type=` must name the
architecture (`usr-x86-64`): a bare `usr` means the build machine's, and forge
refuses it. Test boots reach the kernel command line through SMBIOS
(`io.systemd.stub.kernel-cmdline-extra`) and run on `-snapshot`, so the disk
stays as built. `./eqos run disk` boots it for real and keeps what changes.

## Updates and rollback

A release is one version's /usr image and UKI
(`equanticos_<version>.usr-x86-64.raw`, `equanticos_<version>.efi`), served
over HTTPS next to a `SHA256SUMS` manifest and its detached OpenPGP signature
`SHA256SUMS.gpg`. systemd-sysupdate (`/usr/lib/sysupdate.d/`, `Verify=yes`)
checks the signature with gpg against `/usr/lib/systemd/import-pubring.pgp`,
then every file against the manifest, and installs: the /usr image into the
free slot, never over the running version, and the UKI into the ESP with
three tries (`equanticos_0.2+3-0.efi`).

- systemd-boot boots the newest entry with tries left, spending one per boot.
- systemd's own `systemd-boot-check-no-failures.service` decides whether a
  boot is good: no failed units. `boot-complete.target` requires it, and
  systemd-bless-boot then drops the counter (`equanticos_0.2.efi`): the
  version is kept.
- A version whose boots never complete runs out of tries
  (`equanticos_0.2+0-3.efi`) and systemd-boot goes back to the previous one.

The `disk` image's scenarios run each in one QEMU run, the guest rebooting
itself, against a real HTTPS server in the toolbox (10.0.2.2 to the guest).
The server's URL and the test CA reach the guest as systemd credentials over
SMBIOS, so the image under test is the one that ships.

| Scenario | Proves |
|---|---|
| `update` | 0.1 installs 0.2, boots it, 0.2 is blessed |
| `rollback` | a 0.2 with a unit that always fails is abandoned after three boots; 0.1 is back |
| `untrusted-signature` | a manifest signed by a key the image does not trust is refused before any download; slot B stays `_empty` |
| `corrupt-download` | a /usr image changed after signing fails its checksum; nothing gets a UKI, and slot B keeps the "partial" type that nothing mounts |

No unit is enabled unless a preset names it: systemd ships no closing
`disable *`, and without `99-equanticos-default.preset` the first boot would
enable everything, automatic update and reboot timers included.

## Keys

`out/keys/` (never committed) holds what forge makes on first use:

- `release.secret.pgp`: signs update manifests; its public half becomes every
  image's `import-pubring.pgp`. It is a **development key**. Release builds
  must sign with a key kept off developer machines and ship its public half.
- `untrusted.secret.pgp`: the key no image trusts, for `untrusted-signature`.
- `tls/`: the test CA and the update server's certificate.

## Graphics

The desktop is `eqos-compositor`, eQuanticOS's own Wayland compositor, in
Rust on Smithay (`desktop/compositor`, built by `recipes/eqos-desktop`). It
drives the display through KMS and draws with OpenGL ES through Mesa's GBM and
EGL (Smithay's `DrmCompositor` and `GlesRenderer`), reads input through
libinput, keymaps through xkbcommon, and gets its devices from logind through
libseat, built with the logind backend only.

Every image that boots systemd has a system bus, run by dbus-broker (with
expat for its launcher's configuration), and logind on it; the disk image's
initrd has none. The compositor runs in a
logind session of type `wayland` on seat0 and VT 1: its unit names a PAM
service (`PAMName=eqos-compositor`), and Linux-PAM's `pam_systemd` registers
the session before the compositor starts. Linux-PAM is built without
`pam_unix` (nobody logs in with a password yet), and its build takes libcrypt
from libxcrypt, which glibc no longer ships.

Mesa is built with llvmpipe, on LLVM built from source (`recipes/llvm`): on a
display no GPU driver claims (QEMU's virtio-gpu), GBM falls back to
`kms_swrast`, which draws with llvmpipe, so the GPU path runs in every test.
radeonsi comes with real hardware. LLVM's cross build runs tools built for the
build machine (`recipes/llvm-native`), which no image may ship: forge refuses
an image that holds an ELF file for a machine other than x86-64.

The compositor draws text with cosmic-text (shaping, layout and rasterising,
in Rust), from the fonts under `/usr/share/fonts`. The desktop image ships
Inter (`recipes/font-inter`), the typeface the design system names for the
interface, and the compositor's first text is a label, "eQuanticOS", at the
bottom left of the desktop.

A window whose client asks for it through xdg-decoration gets the system's
frame: the compact titlebar of the design canvas (boards 02 and 03), with the
title in Inter centred on the window and close, minimise and maximise on the
left, drawn by `desktop/chrome` (pictures painted on the CPU, tested on the
build machine). Dragging the bar moves the window, a double-click or the
maximise control fills the work area and restores it, minimise sends it to its
app's tile in the dock, and close asks the client to close. A framed window has
12 px corners all round, its content cut to them on the GPU, and casts the
design's shadow, deeper when it is active; maximised, it meets the screen with
square corners and no shadow. Its sides and corners are grips, lit when the
pointer is over them: dragging one resizes the window, the other sides staying
where they were. Dragged by its bar to the screen's edges, a window snaps: the
top edge maximises it, a side gives that half of the work area, and a side near
a corner that quarter, previewed once the pointer has stayed there 150 ms;
dragged again, it comes back out at its own size. Near the work area's sides or
another window's, a dragged window is pulled onto them, a guide showing the
line it took; with Alt held it is not pulled and does not snap. A client that
does not ask draws its own frame, as the protocol says.

The compositor draws the top bar of the design canvas (board 07) across the top
of the screen, above every window: the eQuantic symbol, the active app's name
(its desktop entry's `Name`, or the window's title) and the clock in the
system's time zone, updated as the minute turns. The bar is solid until the
glass comes.

Along the bottom, above every window, the compositor draws the dock of the
same board: one tile per open app, in the order the apps opened, with the
first letter of its name until apps ship icons and a dot because it runs. The
tile under the pointer rises with its name above it; a click brings the app's
front window forward, minimised or not. Windows are placed and maximised in
the work area between the top bar and the dock's reserve, and dragged below
the top bar.

Clients draw in software (wl_shm), hand over dma-bufs (linux-dmabuf, which
the compositor imports into OpenGL ES), or draw with EGL through Mesa's
Wayland platform (libwayland 1.26). In QEMU, Mesa's EGL clients fall back to
software and send wl_shm buffers; dma-bufs are proved by a client that
allocates one itself. It runs as
`eqos-compositor.service` (`Type=notify`: ready once its first frame is on the
screen), with its socket in the session's runtime directory,
`/run/user/0/wayland-0`.

Outside a test boot, the desktop session opens its autostart apps: once the compositor is ready,
`equanticos-session.service` hands its socket to the session's user manager and starts
`equanticos-session.target` there, which binds `graphical-session.target` and wants
`xdg-desktop-autostart.target`. systemd's XDG autostart generator makes the apps from
`/etc/xdg/autostart`, where the desktop image lists the software probe and the dma-buf probe, the
second opening once the first has drawn, so it lands on top. Test boots start none of them.

The `desktop` test requires the compositor to report `renderer=gles:`, and the
label drawn in Inter with its region matching `images/desktop/golden/label.ppm`
(a reference picture, rewritten only with `FORGE_UPDATE_GOLDENS=1`), then
drives it like a person would. `boot-check` starts three Wayland clients, each
window centred on top of the one before: `probe-client` (wl_shm, 640x400
green), `probe-dmabuf` (linux-dmabuf, 480x300 lime) and `probe-gl` (EGL and
OpenGL ES, 320x200 blue), which waits for a click. Each asks for the
compositor's frame. forge reads the screen back through QMP's `screendump` and
checks the desktop, the windows and their bars (two more reference pictures,
the active bar and an inactive one), moves the pointer through QEMU's virtio
tablet and checks the arrow under it, drags the GL window by its bar, clicks,
and the click must reach the GL client. It reads the dock with its three apps,
switches between two of them from it, closes the dma-buf window through its
close control, snaps the software window to the left half and the top-right
quarter, reading each preview with the drag held, and drags it back out,
pulls it against the left side, reading the guide, and drags it off with Alt
held, minimises it and brings it back from its tile,
maximises it and restores it with a double-click on its bar, and `boot-check`
must report that each client
received what it was sent (`[[test.display]]` in `images/desktop/image.toml`).
The last screenshot stays in `out/images/desktop/`.

Recipes can build from this repository instead of a download (`local =
"desktop"`); Rust builds cross-compile against the target's standard library,
which the toolbox installs as `libstd-rust-dev:amd64`.

## Network and trust

networkd brings wired networks up with DHCP (`89-equanticos-ethernet.network`)
and resolved answers lookups, with no fallback DNS servers built in. The boot
never waits for the network. HTTPS trusts Mozilla's CA set
(`ca-certificates`, in /usr so updates refresh it) plus anything added to
`/etc/ssl/certs`.

## Stage 0

The toolchain is the toolbox's cross GCC (Debian's). `gcc-runtime` copies its
`libgcc_s` into the image instead of building it. Both go away when we build
our own GCC.

Image tools also come from the toolbox: systemd-repart, mkfs.erofs,
mkfs.ext4, mkfs.vfat and systemd-sysusers (which writes the initrd's
`/etc/passwd` and `/etc/group`). They only write files and filesystems; none
of them ships in the image.

## Status

- Milestone 1: kernel, glibc and busybox boot in QEMU to a shell.
- Milestone 2: systemd 262 as PID 1, booting clean.
- Milestone 3a: a GPT disk boots through UEFI, systemd-boot, a UKI and a
  systemd initrd into /usr slot A.

- Milestone 3b: systemd-sysupdate installs a new version into slot B; a
  version that boots clean is kept, one that does not is rolled back by boot
  counting.

- Milestone 4: updates come over HTTPS with signed manifests; a bad
  signature or a changed file is refused and the machine stays as it was.

- Milestone 5a: pixels reach the screen through kernel modesetting, checked
  in a screenshot of the display device.

- Milestone 5b: our own Wayland compositor shows a client's window, moves the
  pointer and delivers a click, each proved on the screen and at the client.

- Milestone 6a: the compositor draws with OpenGL ES through Mesa (GBM, EGL),
  softpipe underneath in QEMU.

- Milestone 6b: clients draw with EGL in their own windows, and hand over
  dma-bufs through linux-dmabuf.

- Milestone 7a: the compositor draws text in Inter, checked against a
  reference picture.

- Milestone 7b: Mesa draws with llvmpipe, on LLVM 23 built from source.

- Milestone 8a: windows get the system's frame: a titlebar whose controls
  close, maximise and restore, and which moves the window.

- Milestone 8b: a system bus and logind on every image with systemd; the
  compositor runs in a logind session, and systemd's own health check blesses
  a boot.

- Milestone 8c: the top bar: the eQuantic symbol, the active app and the clock.

- Milestone 8d: windows get rounded corners and the design's shadows.

- Milestone 8e: windows are resized from their edges and corners.

- Milestone 8f: the dock holds the open apps, brings one forward on a click,
  and takes minimised windows.

- Milestone 8g: windows snap to the screen's edges, halves and quarters, with a
  preview, and come back out.

- Milestone 8h: a dragged window is pulled onto the edges near it, with a
  guide, and Alt drags it freely.

- Milestone 8i: two windows share the screen: after a half snap, the snap
  assist offers the other windows for the free half, and a side two windows
  share resizes both.

- Milestone 8j: the shell's controls stand on glass: the top bar, the dock
  and the snap assist's card blur and saturate what is behind them.

- Milestone 8k: the glass's tint follows what is under the bars: their ink
  turns dark over light content, and the fill keeps it at 4.5 : 1.

- Milestone 8l: the window menu: resting on a window's maximise control
  offers its halves and arrangements with the windows behind it, each
  outlined before it is chosen, and Super's keys do the same.

Next: the rest of the shell (the launcher, the glass).
