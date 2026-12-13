# Proposal

Closes #23, a sub-issue of the epic #22 (Engineering workflow).

## Why

Until now eQuanticOS was built on `main` directly: every milestone was a commit pushed by hand, with
its rules in a short `CLAUDE.md` and nothing that checked them. The other eQuantic repositories work
by a written agreement that tools enforce (issues on a board, branches and pull requests, review,
commit messages with no attribution, specs that move with the code), and eQuanticOS has grown enough
(a compositor, a desktop test, a five-language wiki) to need the same.

## What Changes

For someone building the OS, nothing changes: `./eqos` and every image behave as before. For someone
changing it:

- **The working agreement is written once, in two places.** `CLAUDE.md` gains the Workflow section
  eQuantic.UI works by, adapted to this repository, and `AGENTS.md` carries the same text for other
  agents; CI fails when the two differ.
- **Every change starts from an issue on the eQuanticOS board** (Project 18), created whole by
  `scripts/new-issue.py`; a session's hook refuses other ways of creating one. `scripts/roadmap.py`
  reports the board's dates and forecast.
- **Branches and pull requests.** `main` takes a pull request only, with CI green and one approval;
  the owner's own pull requests are approved by a workflow that checks every commit is the owner's. A
  session's hook refuses a branch named outside `<type>/<slug>`.
- **Review.** Copilot's review, three rounds at most; the `secondary-pr-review` skill when Copilot
  cannot run.
- **Commit messages** carry no attribution of any tool, checked by CI on every pull request and on
  `main`, and the project's Claude Code settings write none.
- **Specs move with the code**, under `openspec/`, with a pinned CLI and a CI gate.
- **CI** runs the light checks on GitHub Actions; the boots stay the author's to run until #24.
- **The repository's front matter:** `GOVERNANCE.md`, `SECURITY.md`, `CONTRIBUTING.md`,
  `CODE_OF_CONDUCT.md`, `LICENSE` (MIT, as forge already declared) and `.github/FUNDING.yml`.

Parts reached: the repository's Markdown, `.claude/`, `.agents/`, `.github/`, `scripts/`,
`tools/openspec/` and `openspec/`. No recipe, image, forge or compositor code changes, and no source
is added.

## Capabilities

- `working-agreement` (new): how a change reaches `main`, and what a session starts from.
