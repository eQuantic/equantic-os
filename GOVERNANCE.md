# Governance

eQuanticOS is maintained by one person: Edgar Mesquita
([@edgarmesquita](https://github.com/edgarmesquita)). This page says how decisions
are made today, so nobody has to guess. It will change as the project grows, and
changes land here first.

## Roles

- **Maintainer.** Edgar. Final say on scope, architecture, the reference hardware,
  releases and what merges. Holds the release key, which never touches this
  repository.
- **Contributors.** Anyone who opens an issue or a pull request. No formal
  membership, no committee. Sustained, high-quality contribution is how someone
  earns more responsibility; there is no application form. An issue is taken by
  assigning it to yourself, and one labelled `good first issue` is kept for
  someone's first contribution. [CONTRIBUTING.md](CONTRIBUTING.md) says how to
  work, and the [Code of Conduct](CODE_OF_CONDUCT.md) how to behave.
- **Sponsors.** People and companies who fund the work through
  [GitHub Sponsors](https://github.com/sponsors/eQuantic). Sponsorship buys time
  and priority in triage. It does not buy features, votes or a roadmap seat.

## How decisions are made

- **In the open.** Design discussion happens in issues, on the
  [board](https://github.com/orgs/eQuantic/projects/18) and in pull requests. A
  decision that is not written down there did not happen.
- **Proved, not claimed.** A change is done when the image it reaches boots and
  passes its test, and what a test checks is what the image itself reports or
  shows on its screen. A source is used only once its checksum is verified.
- **One change at a time.** Behaviour changes go through an OpenSpec change in
  the same pull request, so the specs on `main` always match the code.
- **The maintainer merges.** Every pull request is reviewed before merge,
  including the maintainer's own. CI has to be green; a red check blocks merge.

## How the code is written

- Most of the code, recipes, tests and documentation are written by AI coding
  agents (Claude Code), working under the maintainer's direction. The maintainer
  decides what is built, reviews what is proposed, and decides what merges.
- The agents follow the repository's own rules, in [CLAUDE.md](CLAUDE.md) and
  [AGENTS.md](AGENTS.md): every change starts from an issue, proves itself with a
  boot, and goes through the same review and CI as any other pull request.
- Reviews are made by automated reviewers (GitHub Copilot, or a secondary review
  when Copilot cannot run), and the maintainer merges.

## Releases

- eQuanticOS has no releases yet: each milestone is a commit on `main`, listed in
  the wiki's [Changelog](https://github.com/eQuantic/equantic-os/wiki/Changelog).
- Releases will be signed with a key kept off developer machines and served from
  `updates.equantic.tech`; until then, every image signs its updates with a
  development key and trusts nothing else.
- Security fixes land on `main` first. See [SECURITY.md](SECURITY.md).

## Money

- Sponsorship goes to the eQuantic organisation and funds time on the reference
  hardware and the desktop.
- No feature is promised in exchange for sponsorship, at any tier.

## Continuity

- The code is MIT. If the maintainer stops, anyone can fork and continue; that is
  the point of the licence.
- Every component is built from a pinned, verified source by recipes in this
  repository, so anyone can rebuild the whole system from it with nothing but
  Docker.

## Changing this page

Open an issue or a pull request. The maintainer decides, in the open, with the
reason written down.
