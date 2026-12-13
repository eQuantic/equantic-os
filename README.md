# eQuanticOS

A Linux distribution built from source, aiming at macOS-level quality on a
small set of reference hardware.

This repository holds the base system: the recipes that build every component
from source, the images that combine them, and `forge`, the Rust tool that
does both.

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
./eqos run minimal          # boot it with the console here (Ctrl-A X quits)
```

## Layout

| Path | What |
|---|---|
| `recipes/<name>/recipe.toml` | how to build one component; other files in the folder are inputs too |
| `images/<name>/image.toml` | kernel, packages, kernel command line and boot test of an image |
| `images/<name>/overlay/` | files copied over the image's root filesystem |
| `forge/` | the build tool |
| `toolbox/` | the build container |
| `out/` | downloads, packages, logs and images (not committed) |

## How a build works

1. A recipe's **key** is a hash of every file in its folder plus the keys of
   its dependencies. A package with that key already in `out/pkgs/` is reused.
2. The source tarball is downloaded once to `out/sources/` and refused unless
   its sha256 matches the recipe.
3. The build script runs in a scratch tmpfs with a **sysroot** holding every
   dependency, so it compiles against what we built, not the toolbox's
   libraries. It gets `SRC`, `SYSROOT`, `DESTDIR`, `FILES`, `TARGET`,
   `CROSS_COMPILE` and `JOBS`, plus two opt-in ways to aim a build system at
   the target and the sysroot: `. "$TOOLCHAIN_ENV"` (sets `CC`, pkg-config and
   `HOST_ARGS` for autotools) and `--cross-file "$MESON_CROSS_FILE"` (meson).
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
| `base` | systemd | `systemctl is-system-running --wait` says `running`: no unit failed |

`base` masks two things for now: `getty.target` (there is no `agetty` yet; a
root shell on the serial console stands in, outside test boots) and
`systemd-firstboot`, whose place the eQuanticOS onboarding will take.

## Stage 0

The toolchain is the toolbox's cross GCC (Debian's). `gcc-runtime` copies its
`libgcc_s` into the image instead of building it. Both go away when we build
our own GCC.

## Status

- Milestone 1: kernel, glibc and busybox boot in QEMU to a shell.
- Milestone 2: systemd 262 as PID 1, booting clean.

Next: a disk image with A/B partitions and UEFI boot, then the desktop.
