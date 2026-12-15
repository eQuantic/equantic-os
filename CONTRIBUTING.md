# Contributing to eQuanticOS

Thanks for wanting to help. eQuanticOS builds a whole Linux system from source, and every change is
proved by booting it, so contributing is mostly: find the issue, make the change, boot it, open the
pull request.

## What to work on

The [board](https://github.com/orgs/eQuantic/projects/18) is the work, and the wiki's
[Roadmap](https://github.com/eQuantic/equantic-os/wiki/Roadmap) is the plan. Take an issue by
assigning it to yourself and moving it to In progress; one already In progress is someone's. An issue
labelled `good first issue` is kept for a first contribution. For something that has no issue yet,
open one first and say what it would change for someone building or running the OS.

## Building

You need Docker; everything else runs in the toolbox container. The
[Getting Started](https://github.com/eQuantic/equantic-os/wiki/GettingStarted) page takes you from a
clone to a first boot, and the [Tutorial](https://github.com/eQuantic/equantic-os/wiki/Tutorial) from
a new recipe to an image that proves it.

```bash
./eqos test base
```

## The bar

- **The proof is a boot.** `./eqos test <image>` passes for every image your change can reach.
- **Fail loudly.** A build step that can drop something silently is followed by a check that fails
  the build; a test checks facts the image reports, not exit codes.
- **Every source pinned and verified**, with a comment saying how its sha256 was checked.
- **Documentation moves with the change**: the wiki, in all five languages it is written in.
- **A design opens with its prior art**: what the upstream project already provides, how Fedora
  solves it, and how Fedora, Debian, Ubuntu and the closest peers built it, starting from
  [docs/PRIOR-ART.md](docs/PRIOR-ART.md). The idea is taken, never the code.

[CLAUDE.md](CLAUDE.md) states the rules at length, and its Workflow section (the same text as
[AGENTS.md](AGENTS.md)) is the working agreement for people and agents alike: branches, commits,
pull requests, review, OpenSpec and the wiki.

## Commits and pull requests

- A branch per change, `<type>/<slug>` (`fix/the-initrd-finds-its-partitions`), never on `main`.
- Commits in English, `emoji type: description` (`✨ feat: …`, `🐛 fix: …`), with no attribution
  line of any tool.
- The pull request follows the template, closes its issue (`Closes #N`) and says, under Proof, which
  images you booted and what they printed.

## Reporting

A bug or an idea: open an issue from its template. A vulnerability: see [SECURITY.md](SECURITY.md),
never a public issue.

## License

By contributing, you agree that your contribution is licensed under the [MIT License](LICENSE).
