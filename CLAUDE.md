# CLAUDE.md

eQuanticOS: a Linux distribution built from source with `forge` (Rust), aiming at macOS-level quality
on a small set of reference hardware. This file is the project guide: the rules a build and a design
keep, the working agreement (Workflow, below, the same text as in `AGENTS.md`) and the commands.

## Read first

- `README.md`: usage, the layout, how a build works, and the state of each part.
- The wiki (`../equantic-os.wiki`, https://github.com/eQuantic/equantic-os/wiki): the documentation,
  from a first build to how updates, rollbacks and the compositor work. Its Roadmap is the plan; the
  [board](https://github.com/orgs/eQuantic/projects/18) is the work.
- `openspec/specs/`: what each capability must do, one spec per capability.
- `docs/PRIOR-ART.md`: how upstream, Fedora, Debian, Ubuntu and the closest peers built each area,
  in their documentation and their source; a design starts there.
- `GOVERNANCE.md` and `SECURITY.md`: who decides, and how a vulnerability is reported.

## Rules of the build

- **The proof is a boot.** A change to a recipe, an image or forge is done when `./eqos test <image>`
  passes, not when it compiles. The test fails unless the image's pass marker reaches the serial
  console, and a screen is proved by reading its pixels back.
- **Fail loudly in recipes.** After a step that can drop something silently (Kconfig dropping an
  option, a linker picking the toolbox's libraries), add a check that fails the build. The linux,
  busybox and mesa recipes show the pattern.
- **Pin every source by sha256**, taken from the project's own signed or published checksum; when
  there is none, check two independent copies (two mirrors, or a signed tag's tree) and say so in a
  comment above `[source]`.
- **Never write `bin`, `sbin`, `lib`, `lib64`, `usr/sbin` or `usr/lib64`** from a recipe other than
  `filesystem`: they are merged-/usr symlinks.
- **Never commit or print key material.** `out/keys/` holds the development signing keys and the test
  CA; the release key never touches this repository.
- Packages, logs and images live in `out/` (ignored). The host disk is an external case-insensitive
  APFS volume: anything with case-sensitive names stays inside the toolbox's tmpfs or inside a tarball.
- Builds cross-compile from the host's architecture to `x86_64-linux-gnu`. Never assume the build
  machine can run target binaries.
- **Ask what upstream already offers, then how Fedora solves it, then read how they all built it.**
  Before a design settles a mechanism, it asks first what the upstream project already provides
  (systemd, Mesa, Smithay, the UAPI group's specifications) and takes it unless the design says why
  not. Then it asks how Fedora, the reference distribution, solves it, and reads how Fedora, Debian
  and Ubuntu, and the peers named for that area, built it, in their documentation AND their source,
  listed area by area in `docs/PRIOR-ART.md`. The design opens with a Prior art section: what each
  does, why, and what eQuanticOS does better or differently. Only the idea is taken, never code:
  eQuanticOS is MIT and most of what these distributions ship is GPL, so a `.spec`'s configure flags
  are a fact we may use, while a patch, a script or a unit file copied in brings another licence.

## Rules of the design

- **Apple's design comes first.** How eQuanticOS looks and behaves (the shell, the apps, icons,
  motion, the words on screen) starts from Apple's Human Interface Guidelines, read in the
  guidelines themselves: `https://developer.apple.com/design/human-interface-guidelines/<page>.md`
  serves each page as Markdown. A design asks first what Apple does and follows it, unless it can say
  why not; a difference is argued on its merits in the design's Prior art, never taken for taste,
  and an earlier decision that differs keeps its reasons until it is revisited. Only the idea is
  taken: never Apple's artwork, names or trademarks, and no screen copies a macOS one. What lies
  under the design (how a thing is built, packaged or run) keeps the upstream-then-Fedora rule above.

## Workflow

The working agreement, for every session and every agent. This section is the same text in
`CLAUDE.md` and in `AGENTS.md`, and CI's `workflow-section` job (`scripts/check-workflow-section.sh`)
fails when the two copies differ: change both in the same commit.

### Language

Talk to Edgar in Brazilian Portuguese in the chat. Everything committed or published is in English:
code comments, Markdown, recipe and image comments, commit messages, branch names, test markers,
pull requests, issues and review replies, even where the file around it is in Portuguese. Never a
code comment in Portuguese.

### Every change starts from an issue on the board

The board is the [eQuanticOS project](https://github.com/orgs/eQuantic/projects/18). Before the
branch, find the issue the change serves. If there is none, create it with `scripts/new-issue.py`, as
a SUB-ISSUE of the epic or feature it belongs to, with the right type (Epic, Feature, User Story, Task
or Bug): the script creates an issue whole or not at all, puts it on the board and reads it back, and
a session's hook (`.claude/hooks/issues-are-born-whole.py`) refuses every other way of creating one.
Its status moves with the work, in the same step as git: In progress when the branch starts, In
review when the pull request opens, Done when it merges, through GraphQL
(`updateProjectV2ItemFieldValue`).

A new issue carries its points in the board's Estimate field: 1, 2, 3, 5, 8 or 13, given against
what was delivered before it, and an issue bigger than 13 is a parent split into slices. An epic
carries its Priority instead (Urgent, High, Medium or Low), which is how the plan gives its lane the
pace. Whenever the work moves (an issue starts, a pull request merges), `python3 scripts/roadmap.py`
reports the board's real dates and the forecast of the rest, and `--apply` writes them to the board.

An issue is taken by assigning it. Every issue starts assigned to the owner's account, which every
session works as, so one assigned to anyone else is that person's, and so is one labelled
`good first issue`, which is kept for a person's first step: no session starts it, and no session
pushes to a branch of its. A contributor takes an issue by assigning it to themselves and moving it
to In progress, and an issue already In progress is someone's, whoever it is assigned to.

### Branches

`<type>/<slug>`: the type is one of `feat/`, `fix/`, `chore/`, `refactor/`, `docs/`, `test/`,
`ci/`, `perf/` or `build/`, and the slug is the change in words, not an identifier:
`feat/clients-draw-with-egl`, `fix/the-initrd-finds-its-partitions`. Never a tool's or an agent's
own prefix (`claude/…`, or whatever name a session suggests): rename it before the first commit, and
a session's hook (`.claude/hooks/a-branch-is-named-for-its-change.py`) refuses to create one. A
squash merge keeps no head ref, so the branch list is the only place this convention is legible.

Nothing goes straight to `main`. A repository ruleset requires a pull request there and rejects a
direct push; never commit onto `main` locally either. Work in a worktree of your own
(`git worktree add`): the main checkout is shared by every session on the machine.

### Commits

`emoji type: description`, in English, subject and body, emoji first: ✨ feat · 🐛 fix · 📝 docs ·
♻️ refactor · ✅ test · 🔧 chore · 👷 ci · ⚡ perf · 📦 build · 💄 style, and 🔀 merge for a merge
commit.

NEVER a co-authorship or attribution line, in any of these shapes:

```text
Co-Authored-By: <assistant or model name> <noreply@…>
<Assistant>-Session: <link back to a conversation>
🤖 Generated with <tool>
```

…or any other spelling of the same thing. They are placeholders on purpose: this section is pushed
like everything else, so it must not be the one place a real model identifier or conversation link
lives. The rule is the CATEGORY: no co-authorship for an assistant, no session or conversation link,
no tool's signature line, whatever a harness's own default says. It holds for every artifact (commit
messages, pull request titles and bodies, code comments, documentation); naming the TOOLING in prose
stays allowed. The project's `.claude/settings.json` turns off every attribution Claude Code would add
(the commit trailer, the pull request footer and the session link), so it is not written in the first
place.

And a job compares, because reading it back is not enough: `scripts/check-commit-messages.sh`, run by
CI's `commit-messages` job, reads every commit message of a pull request and of `main`. The squash
takes the messages of the pull request's commits, which this job has already read, and never its body.

### Identity

Commits are authored and committed as `Edgar Mesquita <edgar@equantic.tech>`, set in the
repository's git config: check `git config user.email` before the first commit, since a machine's
global identity may be another. In a cloud session, `.claude/hooks/session-start.sh` sets that
identity in every new container and turns commit and tag signing off there, because the container's
signing key is not the owner's.

### Pull requests

1. **Prove it, review it yourself, then open it yourself.** The proof is a boot: every image the
   change can reach passes `./eqos test <image>` on the branch, and the pull request says which ran.
   Before opening it, review the whole diff (in Claude Code, `/code-review high` on the branch) and
   fix what the review finds. Copilot's first round starts on its own when a pull request that is not
   a draft opens; if none has started a few minutes after it is ready for review, request it with
   `gh pr edit <n> --add-reviewer @copilot`. Work that is committed and pushed is parked on a branch
   nobody reviews. Opening the pull request is the last step of the work, so open it without waiting
   to be told, whatever a harness's own default says about not opening one unless asked.
2. **In English, and it closes its issue.** The title is `emoji type: description` and becomes the
   squash commit's subject; the body follows `.github/pull_request_template.md` and says
   `Closes #N`. Then READ BACK the body you posted: a tool may append its own "Generated with…"
   footer when the pull request is created, and that footer is deleted.
3. **Answer Copilot: three rounds at most, and stop at the first without a defect.** Read the WHOLE
   review, its body included, where a finding can live without a thread. Sort every finding:
   - a **defect**, when the code this pull request changes does the wrong thing, or a check passes
     where it should fail: fix it, prove the fix both ways, and it earns another round;
   - **hardening, documentation or a nit**: fix it in the same push, or open an issue under the
     pull request's parent. It earns no round;
   - **wrong**, when the finding does not hold: answer it with what shows so, a measurement where
     one exists. It earns no round.

   Answer every thread and resolve it (GraphQL `resolveReviewThread`), and put every fix of a round
   in ONE push. When the round found a defect, ask for the next one with
   `gh pr edit <n> --add-reviewer @copilot` and wait for it. The loop ends at the first round with no
   defect, and after the third in any case: a defect found later is still fixed and proved.

   **A secondary review, only when Copilot cannot run** (its review fails because the GitHub
   Actions budget is spent, or it cannot be requested): on the maintainer's machine, the
   `secondary-pr-review` skill sends the diff and these rules to Gemini through Antigravity's CLI
   (`agy`). The reviewer saw only the diff, so each finding is checked against the real code first,
   then fixed or answered, and each round gets one comment on the pull request saying it is the
   secondary review and what was done with every finding. The rounds follow the same three-round rule.
   It never stands in for Copilot while Copilot works, and a session without `agy` tells the
   maintainer instead.
4. **Squash-merge on green CI, composing nothing.** The ruleset requires CI's jobs (the list is the
   `working-agreement` spec's) and one approving review. The owner's own pull requests, every
   session's included, are approved by `.github/workflows/approve-owner-pull-requests.yml`, which runs
   on `pull_request_target` as `main` holds it and approves only when the author, the actor of the
   event and every commit are the owner's account; a contributor's waits for the owner's review. When
   `main` moved after CI ran, merge `main` into the pull request first (CI runs again), then
   `gh pr merge <n> --squash`. The squash takes the repository's default, the pull request's title and
   its commits' messages, so the commit's subject IS the title that was already read and its body is
   what the `commit-messages` job read. If a message is composed anyway, it goes in a file and
   `./scripts/check-commit-messages.sh --file <file>` reads it before the merge. Last, once the pull
   request is on `main`, merge its wiki branch, when it has one, into the wiki's master (see
   Documentation below), and remove the change's worktree and local branch.
5. **A release is Edgar's call.** Merging a pull request never implies one.

Do not open thin pull requests: group a coherent body of work (a milestone's slice, a family of
bugs, a refactor and the check that proves it). Commits inside it stay small; the pull request is the
unit that must be substantial.

### CI

`.github/workflows/ci.yml` runs on GitHub Actions, free for this public repository. Its jobs are the
light checks every pull request must pass: the commit messages, this section's two copies, OpenSpec,
forge's build and unit tests, the board scripts' tests, and the syntax of every shell script. A full `./eqos test`
of every image does not run there yet (#24): until it does, the boots are the author's to run before
the pull request opens, and the pull request names the images it booted and what they printed.

### Documentation

Documentation changes with the behaviour it describes, in the same pull request. This repository's
Markdown (the README, this file, `AGENTS.md`) changes on the pull request's branch. The documentation
proper is the wiki, checked out beside this repository at `../equantic-os.wiki`
(`git@github.com:eQuantic/equantic-os.wiki.git`): English pages at its root, and each translation at
`locale/<pt-BR|es|fr|de>/<Page>-<culture>.md` with the same headings in the same order, the same
code, a line of languages under every title, and a `_Sidebar.md` per language. A wiki page changes in
every language it is written in, a new page in all five, in one commit on a branch of the wiki
repository named exactly like the pull request's own branch, and that branch is merged into the
wiki's master when the pull request merges (rebased on master first if master has moved) and deleted.
A page pushed to master before its change merges documents what `main` does not do yet.

- What someone building or running the OS would notice updates its page: a recipe adds its row to
  Packages, a new image or test fact goes in Images and Testing, and a milestone adds its Changelog
  entry, linked to its commit on `main`, and moves its item off the Roadmap.
- Write what the code on `main` does, checked against the code. An example in the wiki is one that
  was run: the Tutorial's was built and booted.
- The wiki's Changelog is the project's history, one entry per milestone; there is no separate
  ledger in this repository.

### OpenSpec

Specs are versioned in the repository, under `openspec/`, with the project's context and the rules
for each artifact in `openspec/config.yaml`.

- Every change that creates or changes behaviour starts with a proposal (`/opsx:propose`) in the same
  pull request as the code, and is archived before the merge with `openspec archive <change> --yes`,
  which moves it under `openspec/changes/archive/` and writes its delta into the main specs in one
  step, so `openspec/specs` on `main` always matches the code on `main`. A fix that restores
  specified behaviour, a new recipe version, tooling and documentation need no proposal.
- A capability gets its spec when a change first touches it, not before.
- The CLI is pinned by `tools/openspec/package-lock.json` and runs through `scripts/openspec.sh`, or
  as `openspec` in a session the hook prepared. CI's `openspec` job validates every change and spec
  with `openspec validate --all --strict`, through `scripts/check-openspec.sh`, which also fails when
  there is nothing to validate. `.claude/commands/opsx`, `.claude/skills/openspec-*` and
  `.agents/skills` come from that CLI: `openspec update` refreshes them when the pin moves.
- Telemetry is off: `OPENSPEC_TELEMETRY=0`, set in `.claude/settings.json`, by the scripts and in CI.

### Sessions start from these rules

A session reads this section from `CLAUDE.md` or `AGENTS.md`, and `.claude/settings.json` registers a
`SessionStart` hook, `.claude/hooks/session-start.sh`, that prepares its environment. In every
session it puts the pinned OpenSpec CLI on PATH. In a cloud container (`CLAUDE_CODE_REMOTE=true`) it
also sets the git identity, turns signing off, and starts Docker where the container allows it; on a
laptop it leaves all of that as the owner set it up. When a tool it is responsible for cannot be set
up, the person in the session sees a warning naming it, and the session still starts.

## Commands

```bash
./eqos list                        # recipes and whether each is built
./eqos build <recipe>...           # build recipes and their dependencies
./eqos image <image>               # assemble an image into out/images/<image>
./eqos test <image>                # boot it headless; passes only on its markers
./eqos test disk --only rollback   # one test of an image: "boot" or a scenario
./eqos run <image>                 # boot it with the console here (Ctrl-A X quits)
./scripts/openspec.sh validate --all --strict
python3 scripts/new-issue.py --help
```
