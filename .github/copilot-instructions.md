# Review instructions

eQuanticOS is a Linux distribution built from source: `forge` (Rust) builds every component from a
recipe (`recipes/<name>/recipe.toml`), assembles images (`images/<name>/image.toml`) and boots them in
QEMU to test them, and the desktop is our own Wayland compositor in Rust (`desktop/`). CLAUDE.md states
the rules at length. Hold every pull request to them, and name the rule when you flag something.

Flag, as a defect:

- A source added or changed without a sha256 pin, or with a comment above `[source]` that does not
  say how the checksum was verified (a signed or published checksum, a signed tag, two independent
  copies that agree).
- A build step that can drop something silently (a Kconfig option, a configure feature, a library the
  linker could take from the build machine) with no check after it that fails the build.
- A test that cannot fail: a marker the image prints whatever happened, a check of an exit code where
  a fact could be checked, a pixel check that would pass on a black screen, a scenario step that
  matches an earlier line.
- A recipe that writes `bin`, `sbin`, `lib`, `lib64`, `usr/sbin` or `usr/lib64` (only `filesystem`
  may: they are merged-/usr symlinks), or installs outside `/usr` what belongs in it.
- Anything that assumes the build machine can run a target binary (builds cross-compile to x86_64),
  or that writes case-sensitive names to the host disk outside the toolbox's tmpfs or a tarball.
- Key material: anything from `out/keys/`, a private key, a token, in any file or message.
- A shell script that interpolates untrusted text (a commit message, an issue body, a file name from
  outside) into a command instead of passing it through the environment or a file.
- A unit enabled without a preset or an overlay saying so, or a boot that waits on the network.

Also check, as the workflow requires: the title is `emoji type: description` in English and the body
says `Closes #N`; the Proof names the images booted and what they printed; a behaviour change carries
an OpenSpec change archived before the merge; the wiki changed in all five languages when the
behaviour it documents did; no attribution or generated-with line anywhere. Everything committed is
in English, code comments included.
