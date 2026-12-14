# software-rendering Specification

## Purpose
How the desktop draws where no GPU driver claims the display, and the guarantee that an image holds
code for its own machine only, whatever was built to make it.

## Requirements

### Requirement: The desktop draws with llvmpipe where no GPU driver claims the display

Mesa SHALL be built with llvmpipe, on LLVM built from source for x86_64, as its software renderer,
and the compositor and its GL clients SHALL draw with it on a display no GPU driver claims.

#### Scenario: The compositor draws with llvmpipe in QEMU

- **WHEN** the desktop image boots in a test boot on QEMU's virtio-gpu
- **THEN** the compositor reports `renderer=gles:llvmpipe`
- **AND** the GL client reports a renderer that starts with `llvmpipe`
- **AND** every window, the pointer and the label read back from the screen as before

#### Scenario: Mesa is built without llvmpipe

- **WHEN** the Mesa recipe builds a gallium library without llvmpipe or without `libLLVM`
- **THEN** the recipe fails

### Requirement: An image holds code for its own machine only

Image assembly SHALL fail when any ELF file in the image's root file system is built for a machine
other than x86-64, and SHALL name the file. Device firmware, under `/usr/lib/firmware`, is code for
the devices' own processors and is left out.

#### Scenario: A build-time tool is listed in an image

- **WHEN** an image lists `llvm-native`, whose programs run on the build machine
- **THEN** assembling the image fails and names `usr/lib/llvm-native/bin/llvm-config`
