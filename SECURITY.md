# Security

## Reporting a vulnerability

Please do not open a public issue for a security problem. Use GitHub's private vulnerability
reporting instead: **Security → Report a vulnerability** on
[github.com/eQuantic/equantic-os](https://github.com/eQuantic/equantic-os/security/advisories/new).
Only the maintainers see the report, and you will hear back there.

Include what you can — the commit you built, the image, how to reproduce it, and what you believe the
impact is. A working reproduction (a recipe, an image or a boot that shows it) is worth more than a
long description.

## What is in scope

- The update path: systemd-sysupdate's configuration in the images, the signed `SHA256SUMS`
  manifest and its verification, the keys an image trusts, boot counting and rollback.
- The boot chain the images build: systemd-boot, the UKIs and their command lines, the initrd, and
  what is mounted read-only and what is not.
- The build: a recipe that fetches a source without verifying it, a build that takes the build
  machine's libraries, forge's handling of keys and of what it downloads.
- The compositor and the system services this repository writes (overlays, units, presets).

Out of scope: vulnerabilities in upstream components (the kernel, glibc, systemd, Mesa…) that this
repository's recipes and configuration do not make reachable — report those upstream, and tell us
if eQuanticOS needs a new version. Also out of scope: the development signing keys forge generates in
`out/keys/`, which are meant to be thrown away.

## Supported versions

eQuanticOS has no releases yet. Fixes land on `main`, and every image is rebuilt from it.

## What to expect

A reply within a few days acknowledging the report, a fix on `main` once it is confirmed, and credit
in the wiki's Changelog if you want it.
