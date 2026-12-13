# Proposal

Closes #4, a Feature under #2 (The desktop).

## Why

Everything the shell will show starts with text: a clock, a menu, a window's title, a notification.
The compositor draws windows and a pointer today, and no text at all, and eQuanticOS ships no font.

## What Changes

- **Inter ships in the image**, the typeface the design system (eQuantic Glass) names for the
  interface: a new `font-inter` recipe installs its static TrueType weights under
  `/usr/share/fonts/inter`.
- **The compositor draws text** with its own stack in Rust, cosmic-text, reading the fonts under
  `/usr/share/fonts`. Its first text is a label on the desktop, "eQuanticOS", in Inter SemiBold at
  the bottom left, under every window.
- **The compositor says what it drew**: in a test boot, a line with the label, the family the font
  system actually chose and the label's box.
- **forge compares a region of the screen with a reference picture**: a `[[test.display]]` step can
  name a `golden` (a PPM file beside the image) and fails when the region differs from it by more
  than the tolerance. The reference is written once with `FORGE_UPDATE_GOLDENS=1`, looked at, and
  committed.

Parts reached: a new recipe (`font-inter`, its zip's sha256 checked against Homebrew's cask), the
compositor (`desktop/compositor`), forge (`display.rs`, `image.rs`), and the desktop image and its
test. The kernel, the base images and the update path do not change.

## Capabilities

- `desktop-text` (new): the compositor draws text in the system's fonts, and a test proves it on the
  screen.
