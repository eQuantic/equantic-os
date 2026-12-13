# Design

## 1. LLVM 23, X86 only, one shared library

Mesa 26.3 adapted gallivm to LLVM 23, and 23.1.7 is the newest LLVM release. llvmpipe needs only the
CPU's own target, X86; AMDGPU is radeonsi's, and comes with it (#10). LLVM is built as one shared
library (`LLVM_BUILD_LLVM_DYLIB`, `LLVM_LINK_LLVM_DYLIB`) and Mesa links it shared, as every
distribution does: one copy on disk for every user of LLVM, and the static archives are not
installed. No clang, no tools in the image, no zlib, zstd, libxml2, terminfo or libffi: llvmpipe
uses none of them. RTTI is on, as distributions build LLVM, so that any C++ consumer can link it.

## 2. A build-time LLVM: `llvm-native`

Cross-compiling LLVM needs `llvm-tblgen` (and `llvm-min-tblgen`) running on the build machine. Mesa
finds LLVM only through `llvm-config` (its meson.build asks for the `config-tool` method), and the
x86_64 `llvm-config` cannot run on the build machine. Buildroot answers both the same way: a host
LLVM of the same version and options, whose `llvm-config` is copied into the target's sysroot, where
it reports the sysroot's paths because `llvm-config` derives its prefix from its own location.

`llvm-native` is that host LLVM, reduced to what is used: it builds `llvm-tblgen`,
`llvm-min-tblgen` and `llvm-config` with the build machine's compiler, configured with the target's
options (`LLVM_TARGETS_TO_BUILD=X86`, `LLVM_TARGET_ARCH=X86`, the default triple
`x86_64-linux-gnu`, the shared library, RTTI), and installs them under `/usr/lib/llvm-native/bin`.
The `llvm` recipe points LLVM's build at them (`LLVM_NATIVE_TOOL_DIR`); the `mesa` recipe copies
`llvm-config` into its sysroot's `/usr/bin` and names it in its Meson cross file.

The two recipes repeat a handful of options. A loud check holds them together: Mesa's recipe asks the
copied `llvm-config` for its version, shared mode, RTTI and targets, and fails unless they are the
x86_64 LLVM's.

## 3. Build-time code never reaches an image

`llvm-native` is the first package built for the build machine. Nothing in forge stops an image from
listing it, and an aarch64 `llvm-config` in an x86_64 image would only fail if someone ran it. So
image assembly reads the header of every regular file in the root file system and fails when an ELF
file names a machine other than x86-64, naming the file. It also catches the older risk the project
guide names: a linker picking the toolbox's own libraries.

## 4. CMake through a toolchain file

forge writes a CMake toolchain file beside the Meson cross file: the system and processor, the
x86_64 compilers with the sysroot, and find-root modes that search the sysroot for libraries and
headers and the build machine for programs. Recipes pass it with `-DCMAKE_TOOLCHAIN_FILE`, as they
pass `--cross-file`. The toolbox gains Debian's `cmake`.

## 5. Proving it

The compositor reports the first word of `GL_RENDERER`, and the desktop test now waits for
`renderer=gles:llvmpipe`; the GL client prints the whole string (`llvmpipe (LLVM 23.1.7, ...)`), and
the test requires it. The screen checks that already read every window and the label back stay as
they are: the picture must be the same whatever rasteriser drew it. Mesa's recipe fails unless its
gallium library needs `libLLVM` and carries llvmpipe's entry point. Every check is proved both ways.
