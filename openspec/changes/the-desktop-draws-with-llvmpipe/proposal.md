# Proposal

Closes #3, a Feature under #2 (The desktop).

## Why

On a machine without a supported GPU, and in QEMU, the desktop draws with Mesa's softpipe: a
reference rasteriser that interprets every shader and was never meant to be fast. llvmpipe compiles
shaders to the CPU's own code with LLVM and spreads the work over every core, and it is what every
desktop Linux falls back to. eQuanticOS should fall back to it too, and the machines it targets
before their GPU driver lands (and the test boots) should draw with it.

## What Changes

- **LLVM is built from source**, cross-compiled for x86_64: one shared library, `libLLVM`, with the
  X86 target only. AMDGPU comes with radeonsi (#10).
- **Mesa draws with llvmpipe** in place of softpipe: GBM's kms_swrast and EGL's software path use it,
  so the compositor reports `renderer=gles:llvmpipe` and GL clients get llvmpipe too.
- **A build-time LLVM for the build machine** (`llvm-native`): `llvm-tblgen`, which LLVM's own build
  runs, and an `llvm-config` that runs on the build machine and describes the x86_64 LLVM, which is
  how Mesa's build finds LLVM. No image ships it.
- **forge gives CMake projects a toolchain file**, as it gives Meson projects a cross file:
  `CMAKE_CROSS_TOOLCHAIN` names a file that points CMake at the sysroot and the x86_64 compilers.
- **An image holds only x86_64 code**: assembling one fails when any ELF file in it is built for
  another machine, so a build-time tool or a library of the toolbox cannot reach an image unseen.
- **The toolbox gains CMake**, which LLVM builds with.
- **The compositor waits for a frame to be drawn before KMS shows it**, when KMS cannot wait itself.
  llvmpipe rasterises in threads, and virtio-gpu takes no fence, so without the wait a window drawn
  last could reach the screen as the region under it.

Parts reached: two new recipes (`llvm`, `llvm-native`, both from `llvm-project-23.1.7.src.tar.xz`,
whose detached signature verified as a good signature by Douglas Yung, an LLVM release manager,
against the keys published at releases.llvm.org; the sha256 also matches the digest GitHub records
for the release asset), the `mesa` recipe, forge (`build.rs` for the toolchain file, `image.rs` for
the machine check), the toolbox's Containerfile, the compositor (`screen.rs`), the GL probe (it
reports its EGL config and the pixel it drew), and the desktop image and its test. The kernel, the
base images and the update path do not change.

## Capabilities

- `software-rendering` (new): where no GPU driver claims the display, the desktop draws with
  llvmpipe, and every image holds code for its own machine only.
