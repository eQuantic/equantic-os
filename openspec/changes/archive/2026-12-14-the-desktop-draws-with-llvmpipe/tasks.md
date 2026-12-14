# Tasks

## 1. The build gets CMake

- [x] 1.1 The toolbox installs Debian's `cmake`
- [x] 1.2 forge writes a CMake toolchain file and exports its path as `CMAKE_CROSS_TOOLCHAIN`. Verify: the `llvm` recipe builds with it and its library is x86-64

## 2. LLVM

- [x] 2.1 `llvm-native`: `llvm-tblgen`, `llvm-min-tblgen` and `llvm-config` for the build machine, configured as the x86_64 LLVM, under `/usr/lib/llvm-native/bin`
- [x] 2.2 `llvm`: LLVM 23.1.7 cross-built for x86_64, X86 only, one shared `libLLVM`, no static archives, no tools. Verify: the recipe fails unless `libLLVM` is x86-64 and exports the X86 target

## 3. Mesa with llvmpipe

- [x] 3.1 Mesa built with `-Dgallium-drivers=llvmpipe` and LLVM shared, through the copied `llvm-config`. Verify: the recipe fails unless `llvm-config` reports 23.1.7, shared mode, RTTI and X86, and unless libgallium needs `libLLVM` and carries llvmpipe
- [x] 3.2 The compositor waits on a frame's sync point when `needs_sync()` says KMS cannot. Verify: without it, the GL window never reaches the screen (screen step 6 reads the window under it); with it, the test passes
- [x] 3.3 The desktop test waits for `renderer=gles:llvmpipe` and for the GL client's `renderer=llvmpipe (LLVM 23.1.7, `; the screen checks are unchanged, the label's reference picture included. Verify: `./eqos test desktop` passes; a softpipe build reports `renderer=gles:softpipe` (milestone 7a's boots), which the first screen step does not accept

## 4. Images hold x86_64 code only

- [x] 4.1 Image assembly fails on an ELF file for another machine, naming it. Verify: every image assembles; with `llvm-native` listed in the desktop image, assembly fails naming its `llvm-config`, `llvm-min-tblgen` and `llvm-tblgen` (e_machine 183, aarch64)

## 5. Documentation and the rest

- [x] 5.1 Every image's `./eqos test` passes: minimal, base, desktop, disk
- [x] 5.2 README and the wiki in all five languages (Graphics, Packages, Toolbox, Images, Changelog, Roadmap), on the wiki branch `feat/the-desktop-draws-with-llvmpipe`
