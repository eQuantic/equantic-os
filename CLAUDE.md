# eQuanticOS

Own Linux base, built from source with `forge` (Rust). See README.md for usage
and how a build works, and the wiki for everything else.

## Rules

- **The proof is a boot.** A change to a recipe, an image or forge is done when
  `./eqos test <image>` passes, not when it compiles. The test fails unless the
  image's pass marker reaches the serial console.
- **Fail loudly in recipes.** After a step that can drop something silently
  (Kconfig dropping an option, a linker picking the toolbox's libraries), add a
  check that fails the build. The linux and busybox recipes show the pattern.
- **Pin every source by sha256**, taken from the project's own signed or
  published checksum; when there is none, check two mirrors and say so in a
  comment.
- **Never write `bin`, `sbin`, `lib`, `lib64`, `usr/sbin` or `usr/lib64`** from
  a recipe other than `filesystem`: they are merged-/usr symlinks.
- **Never commit or print key material.** `out/keys/` holds the development
  signing keys and the test CA; the release key never touches this repo.
- Packages, logs and images live in `out/` (ignored). The host disk is an
  external case-insensitive APFS volume: anything with case-sensitive names
  stays inside the toolbox's tmpfs or inside a tarball.
- Builds cross-compile from the host's architecture to `x86_64-linux-gnu`.
  Never assume the build machine can run target binaries.

## Documentation: the wiki

The documentation is the GitHub wiki, checked out next to this repository at
`../equantic-os.wiki` (`git@github.com:eQuantic/equantic-os.wiki.git`). Its
structure follows `../equantic-ui.wiki`: English pages at the root, each
translation in `locale/<pt-BR|es|fr|de>/<Page>-<lang>.md` with the same headings
in the same order, a line of languages under every title, and `_Sidebar.md`
per language.

- **A change someone building or running the OS would notice updates its wiki
  page in the same piece of work**: English first, then the four translations.
  A recipe adds its row to `Packages`, a new image or test fact goes in
  `Images` and `Testing`, a milestone adds its `Changelog` entry and moves its
  item off the `Roadmap`.
- Write what the code on `main` does, checked against the code; an example in
  the wiki is one that was run (the Tutorial's was booted).
- Wiki commits follow the same message format, in English.
